//! src/train/photo/Kf.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::util::*;
// Gyeongchun set 04, cab 361904 and the door sweep on set 01.
// https://commons.wikimedia.org/wiki/File:Korail_Class_361000.JPG
// https://commons.wikimedia.org/wiki/File:Korail_361901_front.jpg
// https://commons.wikimedia.org/wiki/File:Korail_361908.JPG
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;

const SEAL: f64 = rgb(0x101722);
const BLUE: f64 = rgb(0x1755a2);

// type Edge=number|((x:number)=>number)

fn at(y: &dyn Fn(f64) -> f64, x: f64) -> f64 {
    y(x)
}

// type Skin=(depth?:number)=>Surface

// Two separate reflectors in the slanted oval pocket. The small upper
// marker and lower projector exchange illumination at the other end.
fn cluster<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, d: f64, rear: bool) {
    let housing = |u: f64, v: f64| S(0.022)(d * (0.978 + u * 0.81 + v * 0.586), 1.713 - u * 0.586 + v * 0.81);
    m.round(TRIM, rgb(0x273547), &housing, 0., 0., 0.303, 0.524, 0.147, 6.);
    for marker in [false, true] {
        let x = d * (if marker { 1.055 } else { 0.901 });
        let y = if marker { 1.81 } else { 1.609 };
        let r = if marker { 0.095 } else { 0.127 };
        let lit = marker == rear;
        let n = if m.detailed { 24. } else { 14. };
        let p = |h: f64| S(h)(x, y);
        m.rod(RUBBER, rgb(0x0c111a), p(0.026), p(0.047), r + 0.012, n, r, true);
        m.rod(CHROME, rgb(0xc2c9ce), p(0.047), p(0.067), r, n, r * 0.87, true);
        m.rod(TRIM, rgb(0x303641), p(0.068), p(0.073), r * 0.84, n, r * 0.84, true);
        let color = if marker { rgb(0xff2025) } else { rgb(0xfff4d7) };
        m.rod(
            if lit { LED } else { GEL },
            if lit {
                color
            } else if marker {
                rgb(0x661e28)
            } else {
                rgb(0x8d9498)
            },
            p(0.073),
            p(0.089),
            r * 0.724,
            n,
            r * 0.57,
            true,
        );
        if lit {
            m.sticker(
                PANE,
                [if marker { 4. } else { 2. }, 0., 1., 1.],
                &S(0.115),
                x,
                y,
                if marker { 0.4 } else { 0.55 },
                if marker { 0.4 } else { 0.55 },
            );
        }
        if m.detailed {
            for i in js::range_to(-2., 2.) {
                let h = r * i * 0.16;
                let w = r * js::sqrt(0.34 - js::pow(h / r, 2.));
                m.rod(CHROME, rgb(0xc6c6b9), S(0.09)(x - w, y + h), S(0.09)(x + w, y + h), 0.0019, 4., 0.0019, true);
            }
        }
    }
}

/// The well of the coupler goes on into the panel above the plough: half its width
/// there and the radius of its upper corners. Read from the photograph.
/// https://2427junction.com/61a-1gc05.jpg
const WELL: f64 = 0.525;
const ROUND: f64 = 0.045;
/// The upper edge of the well.
fn well(x: f64) -> f64 {
    let t = clamp((js::abs(x) - WELL + ROUND) / ROUND, 0., 1.);
    1.055 - ROUND * (1. - js::sqrt(1. - t * t))
}

fn plough<R: Fn(f64, f64) -> V>(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, S: &impl Fn(f64) -> R, metal: bool) {
    let base = f.floor - 0.225;
    let z = -f.length / 2.;
    let coat = if metal { ALLOY } else { PAINT };
    let color = if metal { rgb(0xb5babe) } else { rgb(0xd7dcdd) };
    // The rounded cutout descends around the exposed draw head.
    let profile = |x: f64, v: f64| {
        let a = js::abs(x) / g.half;
        [x * (1. - 0.107 * v * v), mix(base, 0.204 + 0.045 * js::pow(a, 4.), v), S(0.)(x, base)[2] + 0.114 * v * v]
    };
    // Roll the lower corners into the sill, leaving a shallow U-shaped
    // opening. The inner lip and the closing panel use the same contour.
    let edge = |v: f64| 0.497 - 0.08 * v - 0.159 * js::pow(clamp((v - 0.49) / 0.25, 0., 1.), 2.);
    for d in SIDES {
        m.patch(coat, color, &(|u: f64, v: f64| profile(d * mix(edge(v * 0.74), g.half, u), v * 0.74)), 18., 7.);
        m.patch(coat, color, &(|u: f64, v: f64| profile(d * mix(edge(0.74), g.half, u), mix(0.74, 1., v))), 18., 3.);
        m.patch(
            coat,
            color,
            &(|u: f64, v: f64| {
                let p = profile(d * g.half, v);
                [p[0], p[1], mix(p[2], g.front + 0.64, u)]
            }),
            1.,
            6.,
        );
        m.patch(
            TRIM,
            rgb(0x414b51),
            &(|u: f64, v: f64| {
                let p = profile(d * edge(v * 0.74), v * 0.74);
                [p[0], p[1], p[2] + u * 0.165]
            }),
            1.,
            7.,
        );
        let p = S(0.022)(d * 0.788, base + 0.03);
        m.housing(TRIM, rgb(0xa2a7a9), p, [0.325, 0.244, 0.12], 0.052, 'z', 3.);
        for j in js::range_to(-2., 2.) {
            m.box_(ALLOY, rgb(0x7b8184), [p[0], p[1] + j * 0.037, p[2] - 0.06], [0.278, 0.017, 0.025]);
        }
        m.round(RUBBER, rgb(0x18202a), &S(0.014), d * 1.12, 0.8, 0.18, 0.23, 0.07, 5.);
        m.rod(CHROME, rgb(0xb6b8b1), S(0.02)(d * 1.126, 0.806), S(0.041)(d * 1.126, 0.806), 0.043, 10., 0.043, true);
        m.rod(TRIM, rgb(0x40474a), S(0.02)(d * 0.561, 0.715), S(0.109)(d * 0.561, 0.715), 0.07, 10., 0.07, true);
    }
    m.patch(coat, color, &(|u: f64, v: f64| profile((u * 2. - 1.) * edge(0.74), mix(0.74, 1., v))), 10., 3.);
    m.box_(RUBBER, rgb(0x11161c), [0., 0.717, z + 0.38], [1.08, 0.73, 0.15]);
    // The sides and the ceiling of the part of the well that is cut into the panel above.
    let mut rim = vec![[-WELL, base]];
    rim.extend(js::range(0., 7.).map(|i| -WELL + ROUND * i / 6.).map(|x| [x, well(x)]));
    rim.extend(js::range(1., 13.).map(|i| (WELL - ROUND) * (i / 6. - 1.)).map(|x| [x, well(x)]));
    rim.extend(js::range(1., 7.).map(|i| WELL - ROUND + ROUND * i / 6.).map(|x| [x, well(x)]));
    rim.push([WELL, base]);
    let lip: Vec<V> = rim.iter().map(|[x, y]| S(0.)(*x, *y)).collect();
    m.loft(RUBBER, rgb(0x11161c), &lip, &lip.iter().map(|[x, y, _]| [*x, *y, z + 0.31]).collect::<Vec<_>>(), false);
    let nose = z;
    let z = z + 0.2;
    m.box_(TRIM, rgb(0x292f32), [0., 0.82, z + 0.172], [0.52, 0.216, 0.461]);
    m.housing(TRIM, rgb(0x525454), [0., 0.84, z - 0.026], [0.445, 0.263, 0.203], 0.032, 'z', 4.);
    m.housing(RUBBER, rgb(0x1d2124), [0., 0.845, z - 0.134], [0.355, 0.194, 0.027], 0.023, 'z', 4.);
    m.rod(TRIM, rgb(0x878784), [-0.075, 0.845, z - 0.143], [-0.01, 0.845, z - 0.256], 0.073, 10., 0.038, true);
    m.box_(CHROME, rgb(0x9f9e91), [0.098, 0.86, z - 0.171], [0.075, 0.08, 0.057]);
    m.box_(TRIM, rgb(0x373c40), [0., 0.62, z - 0.008], [0.425, 0.122, 0.232]);
    m.tube(
        RUBBER,
        rgb(0x1a2023),
        &[[-0.557, 0.717, nose - 0.02], [-0.475, 0.502, nose - 0.044], [-0.334, 0.417, nose - 0.061], [-0.12, 0.433, nose - 0.074], [0.025, 0.514, nose - 0.088]],
        0.032,
        7.,
        false,
    );
    if !m.detailed {
        return;
    }
    for d in SIDES {
        for v in SIDES {
            m.rod(CHROME, rgb(0xc2bcae), [d * 0.19, 0.84 + 0.09 * v, z - 0.12], [d * 0.19, 0.84 + 0.09 * v, z - 0.143], 0.012, 6., 0.012, true);
        }
    }
    // The thin jumper hangs in front of the plate from the left socket.
    let hang = |[x, y]: UV| {
        let v = clamp((base - y) / (base - 0.204), 0., 1.);
        [x, y, S(0.)(x, base)[2] + 0.114 * v * v - 0.045]
    };
    m.rod(CHROME, rgb(0x9b9d99), hang([0.877, 0.79]), hang([0.877, 0.71]), 0.032, 8., 0.026, true);
    m.tube(
        RUBBER,
        rgb(0x1b2023),
        &[[0.877, 0.72], [0.882, 0.54], [0.9, 0.36], [0.96, 0.295], [1.03, 0.33], [1.085, 0.47], [1.115, 0.72]].map(hang),
        0.019,
        7.,
        false,
    );
    for i in js::range(0., 7.) {
        m.box_(ALLOY, rgb(0x939594), [(i - 3.) * 0.048, 0.624, z - 0.126], [0.025, 0.041, 0.012]);
    }
}

// Shared Rotem front moulding. The crown blends into the coach roof at
// the joint, while the lower corners sweep into the cab sides.
pub fn rotem_face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool, metal: bool) {
    let h = g.half;
    let w = 1.202;
    let base = f.floor - 0.225;
    let skin = if metal { ALLOY } else { PAINT };
    let livery = if metal { rgb(0x224ca0) } else { rgb(0x173f92) };
    let roof = |x: f64| g.eave + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
    let cap = |x: f64| roof(x) - 0.132 * js::pow(x / h, 8.);
    let S = |depth: f64| {
        move |x: f64, y: f64| {
            let t = js::abs(x) / h;
            let a = clamp((t - 0.72) / 0.28, 0., 1.);
            let r = clamp((y - 1.45) / 2.3, 0., 1.);
            let roll = 0.16 * t * t + 0.225 * (1. - js::sqrt(1. - a * a));
            let inset = 0.092 * js::pow(t, 2.) * js::pow(clamp((y - 2.19) / 1.29, 0., 1.), 3.);
            [x * (1. - inset), y, -f.length / 2. + 0.068 + roll + (0.295 * js::pow(r, 2.) + 0.049 * js::pow(r, 10.)) * (1. - js::pow(t, 4.)) - depth]
        }
    };
    let panel = |finish: Finish, c: f64, left: f64, right: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, depth: f64| {
        let surface = S(depth);
        m.patch(
            finish,
            c,
            &(|u: f64, v: f64| {
                let x = mix(right, left, u);
                surface(x, mix(at(&lo, x), at(&hi, x), v))
            }),
            js::max(3., js::ceil(js::abs(right - left) * (if m.detailed { 18. } else { 10. }))),
            if m.distant { 3. } else { 6. },
        );
    };
    let q = |x: f64| js::abs(x) / w;
    let low = |x: f64| 2.036 + 0.042 * js::pow(q(x), 2.) + 0.279 * js::pow(q(x), 9.);
    let top = |x: f64| 2.948 - 0.044 * js::pow(q(x), 2.) - 0.037 * js::pow(q(x), 8.);
    let chin = |x: f64| 1.613 + 0.217 * js::pow(q(x), 2.) + 0.474 * js::pow(q(x), 5.);
    let rim = |x: f64| 1.192 + 0.095 * js::pow(q(x), 2.) + 0.369 * js::pow(q(x), 5.);
    let white = |x: f64| rim(x) + 0.215 + 0.175 * js::pow(q(x), 2.);
    // Build the opening from its edges. There is no opaque shell under glass.
    for d in SIDES {
        panel(skin, f.body, d * WELL, d * w, &|_: f64| base, &rim, 0.);
        panel(skin, f.body, d * (WELL - ROUND), d * WELL, &well, &rim, 0.);
    }
    panel(skin, f.body, ROUND - WELL, WELL - ROUND, &well, &rim, 0.);
    panel(PAINT, livery, -w, w, &rim, if metal { &chin } else { &white }, 0.);
    if !metal {
        panel(PAINT, rgb(0xf1f3f2), -w, w, &white, &chin, 0.);
    }
    panel(PAINT, SEAL, -w, w, &chin, &low, 0.);
    panel(PANE, rgb(0x132a39), -w, w, &low, &top, 0.);
    panel(PAINT, SEAL, -w, w, &top, &cap, 0.);
    panel(RUBBER, rgb(0x090d10), -w, w, &(|x: f64| low(x) - 0.035), &low, 0.006);
    panel(RUBBER, rgb(0x090d10), -w, w, &top, &(|x: f64| top(x) + 0.032), 0.006);
    for sign in SIDES {
        let a = sign * w;
        let k = sign * h;
        let outer = sign * 1.554;
        let upsweep = |x: f64| rim(w) + 1.663 * js::pow(clamp((js::abs(x) - w) / 0.352, 0., 1.), 1.68);
        panel(skin, f.body, a, outer, &|_: f64| base, &upsweep, 0.);
        panel(PAINT, livery, a, outer, &upsweep, &cap, 0.);
        panel(skin, f.body, outer, k, &|_: f64| base, &cap, 0.);
        // A narrow black reveal meets the blue shoulder at the top of the glass.
        panel(
            PAINT,
            SEAL,
            a,
            a + sign * 0.041,
            &(|x: f64| chin(w) - 0.04 + 0.313 * js::pow(clamp((js::abs(x) - w) / 0.041, 0., 1.), 0.57)),
            &cap,
            0.004,
        );
        m.patch(
            skin,
            f.body,
            &(|u: f64, v: f64| {
                let p = S(0.)(k, mix(base, cap(k), v));
                [mix(p[0], k, u), mix(p[1], mix(base, g.eave, v), u), mix(p[2], g.front, u)]
            }),
            1.,
            16.,
        );
        cluster(m, &S, sign, rear);
    }
    m.patch(
        skin,
        f.body,
        &(|u: f64, v: f64| {
            let x = h * js::sin((u - 0.5) * js::PI);
            let p = S(0.)(x, cap(x));
            [mix(p[0], x, v), mix(p[1], roof(x), v), mix(p[2], g.front, v)]
        }),
        40.,
        2.,
    );
    let mark = |rect: Rect, finish: Finish, x: f64, y: f64, width: f64, height: f64| {
        let [u, v, du, dv] = rect;
        let P = S(0.029);
        for j in js::range(0., 10.) {
            let a = x + width * (0.5 - j / 10.);
            let b = a - width / 10.;
            let hi = y + height / 2.;
            let lo = y - height / 2.;
            m.card(finish, [u + du * j / 10., v, du / 10., dv], P(a, hi), P(b, hi), P(b, lo), P(a, lo));
        }
    };
    // The Gyeonggang cabs have a round lamp between two signs that stand further apart.
    // https://2427junction.com/61a-1gg01.jpg
    let wide = if metal { 0.98 } else { 0.754 };
    panel(TRIM, rgb(0x1d252f), -wide, wide, &|_: f64| 3.027, &(|x: f64| 3.358 - 0.12 * js::pow(x / wide, 6.)), 0.012);
    mark(PLACARD.service, INK, if metal { 0.46 } else { 0.378 }, 3.17, 0.468, 0.172);
    mark(PLACARD.destination, INK, if metal { -0.54 } else { -0.286 }, 3.17, 0.657, 0.181);
    if metal {
        m.rod(CHROME, rgb(0xa7abad), S(0.014)(0., 3.2), S(0.034)(0., 3.2), 0.066, 16., 0.062, true);
        let (glass, light) = if rear { (TRIM, rgb(0x6d757a)) } else { (LIGHT, rgb(0xfff9e6)) };
        m.rod(glass, light, S(0.035)(0., 3.2), S(0.04)(0., 3.2), 0.05, 16., 0.05, true);
    }
    mark(if metal { PLACARD.emblem } else { PLACARD.operator }, if metal { GLYPH } else { DARK_GLYPH }, 0., 1.521, 0.787, 0.18);
    mark(if rear { PLACARD.tail_number } else { PLACARD.number }, GLYPH, 0., 1.307, 0.724, 0.153);
    // The narrow rescue leaf is on the observer's left.
    let seam = |ax: f64, ay: f64, bx: f64, by: f64| {
        let P = S(0.015);
        let steps = if m.distant { 4. } else { 13. };
        m.tube(
            RUBBER,
            rgb(0x23282b),
            &js::range(0., steps + 1.).map(|i| P(mix(ax, bx, i / steps), mix(ay, by, i / steps))).collect::<Vec<_>>(),
            0.0065,
            5.,
            false,
        );
    };
    seam(0.653, 1.097, 0.653, 2.997);
    seam(0.653, 2.997, 1.227, 2.997);
    seam(1.227, 2.997, 1.227, 1.097);
    seam(1.227, 1.097, 0.653, 1.097);
    let arm = |d: f64| {
        let P = S(0.049);
        m.wiper(P(d * 0.318, 1.884), [P(d * 0.424, 2.075), P(d * 0.997, 2.686)], || {
            m.rod(TRIM, rgb(0x333a40), S(0.015)(d * 0.318, 1.884), P(d * 0.318, 1.884), 0.035, 10., 0.035, true);
            m.tube(RUBBER, rgb(0x161b20), &[P(d * 0.318, 1.884), P(d * 0.421, 2.052), P(d * 0.723, 2.364)], 0.014, 6., false);
            m.tube(RUBBER, rgb(0x111518), &[P(d * 0.424, 2.075), P(d * 0.726, 2.365), P(d * 0.997, 2.686)], 0.012, 6., false);
            if m.detailed {
                m.rod(TRIM, rgb(0x434849), P(d * 0.374, 1.933), P(d * 0.714, 2.373), 0.007, 6., 0.007, true);
            }
        });
    };
    arm(-1.);
    if metal {
        arm(1.);
    }
    plough(m, f, g, &S, metal);
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    rotem_face(m, f, g, rear, false);
}

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, cab: bool) {
    let sign = js::sign(x);
    let p = side_at(x + sign * 0.003);
    let b = f.floor;
    let door = js::abs(x) < f.width / 2. - 0.015;
    let crew = js::abs(z0 + f.length / 2. - 0.48) < 0.001;
    if !door {
        m.sheet(PAINT, BLUE, &p, z0, f.height - 0.411, z1, f.height - 0.286, None);
    }
    if crew {
        return;
    }
    let start = if cab { -5.66 } else { -f.length / 2. };
    if z1 > start {
        m.sheet(PAINT, BLUE, &p, js::max(z0, start), b + 0.588, z1, b + 0.681, None);
    }
    if !cab || z0 > -4.85 {
        return;
    }
    if !door && z1 - z0 > 3. {
        m.sticker(DARK_GLYPH, PLACARD.operator, &side_at(x + sign * 0.008), -4.72, b + 0.43, -sign * 1.04, 0.238);
    }
    // Three tapered ribbons cross the first door. Clip each row against
    // the separate window openings and let the door skin carry its own UVs.
    let limit = |lo: f64, hi: f64, edge: f64, at: f64| {
        let a = js::max(lo, edge);
        let v = js::min(hi, at);
        if a < v { Some([a, v]) } else { None }
    };
    let centre = (z0 + z1) / 2.;
    let half = if door { 0.2225 } else { js::max(0., js::min(z1 - z0 - 1.406, 2.34) / 2.) };
    let ranges = [[0., 0.278, 0.214], [0.64, 0.223, 0.277], [1.194, 0.169, 0.421]];
    for [offset, width, root] in ranges {
        let path = |t: f64| -7.74 + offset + 1.796 * (t * t * (3. - 2. * t));
        let span = |t: f64| width * js::pow(js::sin(js::PI * t), 0.68);
        let strips = if door {
            [[0.04, 0.8425, z0, z1], [0.8425, 1.6875, z0, centre - half], [0.8425, 1.6875, centre + half, z1], [1.6875, 1.86, z0, z1]]
        } else {
            [[0.01, 0.808, z0, z1], [0.808, 1.745, z0, centre - half], [0.808, 1.745, centre + half, z1], [1.745, 2.174, z0, z1]]
        };
        for [min, max, l, r] in strips {
            if l >= r {
                continue;
            }
            let a = clamp((min - root) / (2.137 - root), 0., 1.);
            let v = clamp((max - root) / (2.137 - root), 0., 1.);
            let n = js::ceil((v - a) * 24.);
            for j in js::range(0., n) {
                let t = mix(a, v, j / n);
                let u = mix(a, v, (j + 1.) / n);
                let pair = |s: f64| limit(path(s) - span(s), path(s) + span(s), l, r);
                let left = pair(t);
                let right = pair(u);
                if left.is_none() || right.is_none() {
                    continue;
                }
                let low = b + mix(root, 2.137, t);
                let high = b + mix(root, 2.137, u);
                m.quad(
                    PAINT,
                    BLUE,
                    p(left.unwrap()[0], low),
                    p(left.unwrap()[1], low),
                    p(right.unwrap()[1], high),
                    p(right.unwrap()[0], high),
                    None,
                    None,
                    None,
                );
            }
        }
    }
}
