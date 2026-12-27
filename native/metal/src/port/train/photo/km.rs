//! src/train/photo/Km.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::doorway::{LOW_LIGHT, coat, light, low_lights};
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::photo::{kl, kp};
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::operators::{Operator, Slot, book, paint};
use crate::train::util::*;

// Gimpo Goldline 1119, the recessed six-sided light housings on 1228,
// and the continuous brown sweep around the glazed side of the two cars.
// https://cdn.redaily.co.kr/news/photo/202504/11840_22962_3635.jpg
// https://cdn.redaily.co.kr/news/photo/202407/8393_13596_271.jpg
// https://img.seoul.co.kr/img/upload/2019/08/09/SSI_20190809135421.jpg
const GOLD: f64 = rgb(0xbb925d);
const BRONZE: f64 = rgb(0x38302e);
const BLACK: f64 = rgb(0x11151b);

/// The two windows between the doors and the post between them. Those of the
/// Gimpo cars are read from 1209, next to the width of a door.
/// https://2427junction.com/61a-8gp02.jpg
pub fn lights(code: &str) -> UV {
    if code == "Km" { [1.38, 0.24] } else { [1.02, 0.16] }
}
/// From the corner of the nose to the window ahead of the first door, and its
/// width. The mean of the same photo and of 61a-8gp03.jpg.
pub const FRONT_LIGHT: UV = [1.1, 1.35];
/// The band just encloses the windows (61a-8gp04.jpg).
const BAND: UV = [0.8, 1.7];
/// The edges of the ribbon from the nose where the side begins.
const RIBBON: UV = [0.43, 1.12];

// Surface coordinates are metres above the floor and observer's right.
// Each section gives the outer mask and the clear aperture in half-widths.
// The outlines are estimated from photographs for this game's bodyshell.
// type Row=[y:number,mask:number,glass:number]

// export type Skin=(depth?:number)=>Surface

pub fn moulding<'a>(
    m: &CoachMesh,
    f: &TrainSpec,
    g: &CarSpace,
    rows: &[V],
    body: f64,
    mask: f64,
    bow: f64,
    rake: &'a impl Fn(f64) -> f64,
) -> impl Fn(f64) -> Box<dyn Fn(f64, f64) -> V + 'a> {
    let h = g.half;
    let b = f.floor;
    let z = -f.length / 2.;
    let eave = g.eave - b;
    let S = move |depth: f64| {
        Box::new(move |x: f64, y: f64| {
            let t = js::abs(x) / h;
            let k = clamp((t - 0.72) / 0.28, 0., 1.);
            let setback = bow * (0.39 * t * t + 0.61 * (1. - js::sqrt(1. - k * k)));
            [-x, b + y, z + 0.075 + setback + rake(y) * (1. - 0.79 * js::pow(t, 4.)) - depth]
        }) as Box<dyn Fn(f64, f64) -> V + 'a>
    };
    let front = S(0.);
    let n = if m.distant { 5. } else { 10. };
    for i in js::range(1., rows.len() as f64) {
        let a = rows[(i - 1.) as usize];
        let q = rows[i as usize];
        let nv = if m.distant { 1. } else { js::max(1., js::ceil((q[0] - a[0]) / 0.3)) };
        let band = |mat: Finish, color: f64, u0: f64, u1: f64, v0: f64, v1: f64, count: f64| {
            if u0 == u1 && v0 == v1 {
                return;
            }
            m.patch(mat, color, &(|u: f64, v: f64| front(h * mix(mix(u0, u1, u), mix(v0, v1, u), v), mix(a[0], q[0], v))), count, nv);
        };
        for d in SIDES {
            band(PAINT, body, d * a[1], d, d * q[1], d, n);
            band(PAINT, mask, d * a[2], d * a[1], d * q[2], d * q[1], n);
        }
        band(PANE, rgb(0x182a35), -a[2], a[2], -q[2], q[2], n * 2.);
    }
    let cap = |x: f64| eave + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
    for d in SIDES {
        m.patch(
            PAINT,
            body,
            &(|u: f64, v: f64| {
                let y = mix(-0.225, eave, v);
                [-d * h, b + y, mix(front(d * h, y)[2], g.front, u)]
            }),
            1.,
            9.,
        );
    }
    let last = rows[rows.len() - 1][0];
    m.patch(
        PAINT,
        body,
        &(|u: f64, v: f64| {
            let x = h * js::sin((u - 0.5) * js::PI);
            // Tucked under the row below, whose points stand elsewhere along the bow.
            front(x, mix(last - 0.004, cap(x), v))
        }),
        4. * n,
        3.,
    );
    for top in [true, false] {
        m.patch(
            if top { PAINT } else { TRIM },
            if top { body } else { rgb(0x34363a) },
            &(|u: f64, v: f64| {
                let x = h * js::sin((u - 0.5) * js::PI);
                let y = if top { cap(x) } else { -0.225 };
                [-x, b + y, mix(front(x, y)[2], g.front, v)]
            }),
            4. * n,
            1.,
        );
    }
    S
}

// Follow the bowed mask, including at the corners of the LED glazing.
pub fn legend<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, key: Rect, x: f64, y: f64, w: f64, h: f64, is_number: bool) {
    let [u, v, du, dv] = key;
    let P = S(0.026);
    let n = if m.distant { 4. } else { 10. };
    for i in js::range(0., n) {
        let a = x + w * (i / n - 0.5);
        let b = a + w / n;
        m.card(
            if is_number { GLYPH } else { INK },
            [u + du * i / n, v, du / n, dv],
            P(a, y + h / 2.),
            P(b, y + h / 2.),
            P(b, y - h / 2.),
            P(a, y - h / 2.),
        );
    }
}

pub fn wiper<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, pivot: UV, joint: UV, tip: UV) {
    if m.distant {
        return;
    }
    m.wiper(S(0.055)(pivot[0], pivot[1]), [-0.86, 1.].map(|t| S(0.034)(mix(joint[0], tip[0], t), mix(joint[1], tip[1], t))), || {
        m.rod(TRIM, rgb(0x353a3d), S(0.)(pivot[0], pivot[1]), S(0.055)(pivot[0], pivot[1]), 0.039, 10., 0.027, true);
        m.rod(RUBBER, rgb(0x15181a), S(0.048)(pivot[0], pivot[1]), S(0.071)(joint[0], joint[1]), 0.011, 6., 0.011, true);
        m.rod(TRIM, rgb(0x41464a), S(0.072)(joint[0], joint[1]), S(0.052)(tip[0], tip[1]), 0.009, 6., 0.009, true);
        let mut points: Vec<V> = vec![];
        for i in js::range_to(0., 7.) {
            let t = mix(-0.86, 1., i / 7.);
            points.push(S(0.034)(mix(joint[0], tip[0], t), mix(joint[1], tip[1], t)));
        }
        m.tube(RUBBER, rgb(0x15171b), &points, 0.012, 5., false);
    });
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let S = moulding(
        m,
        f,
        g,
        &[
            [-0.225, 0., 0.],
            [0.058, 0., 0.],
            [0.074, 0.316, 0.],
            [0.116, 0.424, 0.],
            [0.19, 0.496, 0.],
            [0.31, 0.55, 0.],
            [0.49, 0.584, 0.],
            [0.85, 0.614, 0.],
            [0.86, 0.615, 0.504],
            [0.9, 0.617, 0.532],
            [1.68, 0.663, 0.603],
            [1.74, 0.666, 0.591],
            [1.76, 0.667, 0.],
            [2.22, 0.742, 0.],
            [2.275, 0.752, 0.],
        ],
        GOLD,
        rgb(0x24222a),
        0.298,
        &(|y: f64| 0.184 * js::pow(y - 0.12, 2.) / 3.4),
    );
    let h = g.half;
    // The dark crown folds over the roof, unlike the bronze side cheeks.
    m.patch(
        PAINT,
        rgb(0x24222a),
        &(|u: f64, v: f64| {
            let x = (2. * u - 1.) * h * 0.752;
            S(0.009)(x, mix(2.272, g.eave - f.floor + (f.height - g.eave) * js::pow(1. - js::pow(x / h, 2.), 0.29), v))
        }),
        26.,
        3.,
    );
    m.patch(PAINT, BLACK, &(|u: f64, v: f64| S(0.011)((2. * u - 1.) * h * 0.343, -0.219 + 0.123 * v)), 12., 1.);
    // The moulding is proud of the inset dark mask. A brushed metal reveal
    // surrounds the lower U; the wider chocolate ribbon wraps onto the flanks.
    for d in SIDES {
        let mut curve: Vec<V> = vec![];
        for [x, y] in
            [[0., 0.061], [0.318, 0.061], [0.426, 0.11], [0.498, 0.184], [0.556, 0.31], [0.59, 0.492], [0.628, 0.94], [0.681, 1.78], [0.753, 2.23]]
        {
            curve.push(S(0.012)(d * h * x, y));
        }
        m.tube(TRIM, rgb(0xbda688), &curve, 0.014, 6., false);
        let sweep = |x: f64| -0.219 + 0.565 * js::pow(clamp((x - 0.343) / 0.657, 0., 1.), 2.48);
        m.patch(
            PAINT,
            BRONZE,
            &(|u: f64, v: f64| {
                let x = 0.343 + 0.657 * u;
                S(0.011)(d * x * h, mix(sweep(x), sweep(x) + 0.123 + 0.464 * js::pow(u, 3.), v))
            }),
            20.,
            2.,
        );
        m.patch(
            PAINT,
            BRONZE,
            &(|u: f64, v: f64| {
                // It keeps climbing around the corner. The outer edge meets the face
                // and the inner one the side, so no gold shows between them.
                let y = mix(mix(0.346, RIBBON[0], u), mix(0.933, RIBBON[1], u), v);
                let z = S(0.)(h, y)[2];
                [d * (h + 0.005 * js::sin(u * js::PI / 2.)), f.floor + y, mix(z - 0.011, g.front + 0.001, u)]
            }),
            4.,
            4.,
        );
        // Small upper eyebrow and dark sill return of the windshield.
        let edge = S(0.012);
        m.tube(
            RUBBER,
            rgb(0x0d1116),
            &[
                edge(0., 0.86),
                edge(0.5 * d * h, 0.86),
                edge(0.534 * d * h, 0.9),
                edge(0.604 * d * h, 1.68),
                edge(0.59 * d * h, 1.742),
                edge(0., 1.757),
            ],
            0.017,
            6.,
            false,
        );
        for tail in [false, true] {
            let x = d * (if tail { 0.382 } else { 0.594 });
            let y = if tail { 0.443 } else { 0.569 };
            let center = S(0.023)(x, y);
            let outer = S(0.057)(x, y);
            m.rod(RUBBER, rgb(0x0b0c0f), S(-0.018)(x, y), outer, 0.14, 6., 0.128, true);
            m.rod(TRIM, rgb(0x545258), outer, S(0.063)(x, y), 0.109, 6., 0.1, true);
            m.rod(
                if tail == rear { LED } else { PAINT },
                if tail {
                    if rear { rgb(0xff2720) } else { rgb(0x80282c) }
                } else if rear {
                    rgb(0x828281)
                } else {
                    rgb(0xfff5d7)
                },
                S(0.063)(x, y),
                S(0.068)(x, y),
                0.084,
                6.,
                0.084,
                true,
            );
            if !m.distant {
                for j in js::range(0., 6.) {
                    let t = js::PI * j / 3.;
                    let dx = 0.053 * js::cos(t);
                    let dy = 0.053 * js::sin(t);
                    let P = |depth: f64| [center[0] + dx, center[1] + dy, center[2] - depth];
                    m.rod(
                        if tail == rear { LED } else { TRIM },
                        if tail { rgb(0xf8584d) } else { rgb(0xfffbed) },
                        P(0.045),
                        P(0.049),
                        0.013,
                        6.,
                        0.013,
                        true,
                    );
                }
            }
        }
    }
    m.rod(TRIM, rgb(0x343336), S(0.)(0., 0.431), S(0.069)(0., 0.431), 0.127, 18., 0.099, true);
    m.rod(RUBBER, rgb(0x090d11), S(0.068)(0., 0.431), S(0.081)(0., 0.431), 0.082, 16., 0.082, true);
    m.round(RUBBER, BLACK, &S(0.013), 0., 1.968, 0.584, 0.239, 0.039, 5.);
    legend(m, &S, PLACARD.destination, 0., 1.968, 0.535, 0.184, false);
    legend(m, &S, if rear { PLACARD.tail_number } else { PLACARD.number }, 0., 0.204, 0.422, 0.119, true);
    paint(m, Operator::Gimpo, Slot::SymbolOnDark, &S(0.022), -0.52, 1.952, 0.32, 0.13);
    if book().get(Operator::Gimpo).own(Slot::WordOnDark).is_some() {
        paint(m, Operator::Gimpo, Slot::WordOnDark, &S(0.022), 0.512, 1.962, 0.32, 0.15);
    }
    m.rod(CHROME, rgb(0x6f6d70), S(0.022)(-0.085, 0.741), S(0.022)(0.227, 0.741), 0.015, 6., 0.015, true);
    wiper(m, &S, [0., 0.74], [-0.456, 1.241], [-0.707, 1.517]);
}

// A painted window surround follows the jambs, never the moving glazing.
// Passenger doors are 29 mm behind the fixed bodyside.
pub fn window_band(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, color: f64, lower: f64, upper: f64) {
    let side = js::sign(x);
    let P = side_at(x + side * 0.003);
    let b = f.floor;
    let l = z1 - z0;
    let door = js::abs(x) < f.width / 2. - 0.02;
    let cab = js::abs(z0 + f.length / 2. - 0.48) < 0.001;
    let end = z0 < f.doors[0] || z1 > f.doors[(f.doors.len() as f64 - 1.) as usize];
    let twin = matches!(&*f.code, "Kl" | "Km" | "Kp") && !door && !cab;
    let last = z1 > f.doors[f.doors.len() - 1];
    if door && let Some(light) = light(&f.code) {
        let mid = (z0 + z1) / 2.;
        let near = f.doors.iter().copied().find(|z| js::abs(z - mid) < f.door_width / 2.).unwrap_or(mid);
        let hole = near + js::sign(mid - near) * f.door_width / 4.;
        coat(m, color, &P, [z0, z1], [b + lower, b + js::min(upper, 1.857)], hole, b, &light);
        return;
    }
    if twin && last {
        m.sheet(PAINT, color, &P, z0, b + lower, z1, b + upper, None);
        return;
    }
    let [glass, post] = lights(&f.code);
    let w =
        if twin && !end {
            2. * glass + post
        } else if door { js::min(0.565, f.door_width / 2. - 0.142) } else { js::max(0., js::min(l - f.door_width - 0.106, if end { 1.19 } else { 2.34 })) };
    let edge = if cab && f.code == "Kl" { kl::POST - 0.008 } else if cab { 0.322 } else { js::max(0., (l - w) * 0.5 - 0.008) };
    if !cab && !door && w <= 0.15 {
        m.sheet(PAINT, color, &P, z0, b + lower, z1, b + upper, None);
        return;
    }
    let [low, high] = if low_lights(&f.code) {
        [1.277 - LOW_LIGHT / 2., 1.277 + LOW_LIGHT / 2.]
    } else if door {
        [0.771, 1.73]
    } else {
        [0.819, 1.735]
    };
    let start = z0 + (if cab { edge } else { 0. });
    if cab {
        // The lead corner rises from the waist into the dark window band.
        // Keep the entire sweep in the painted post ahead of the glass.
        m.patch(
            PAINT,
            color,
            &(|u: f64, v: f64| {
                let y = mix(lower, upper, v);
                let lead = if f.code == "Km" {
                    js::pow(clamp((y - RIBBON[1]) / (upper - RIBBON[1]), 0., 1.), 1.8)
                } else if f.code == "Kl" {
                    0.72 + 0.28 * js::pow(js::max(0., 1. - 2. * v), 6.)
                } else {
                    js::pow(clamp((y - kp::CORNER) / (upper - kp::CORNER), 0., 1.), 2.)
                };
                P(z0 + edge * mix(lead, 1., u), b + y)
            }),
            1.,
            18.,
        );
    } else {
        m.sheet(PAINT, color, &P, z0, b + low, z0 + edge, b + high, None);
    }
    m.sheet(PAINT, color, &P, start, b + lower, z1, b + low, None);
    m.sheet(PAINT, color, &P, start, b + high, z1, b + js::min(upper, if door { 1.857 } else { 2.244 }), None);
    let tail = if cab && f.code == "Kl" {
        l - kl::POST - kl::LIGHT - 0.008
    } else if cab && f.code == "Km" {
        let [lead, wide] = FRONT_LIGHT;
        m.sheet(PAINT, color, &P, z0 + edge, b + low, z0 + lead - 0.008, b + high, None);
        l - lead - wide - 0.008
    } else {
        edge
    };
    m.sheet(PAINT, color, &P, z1 - tail, b + low, z1, b + high, None);
    if twin && !end {
        let mid = (z0 + z1) / 2.;
        m.sheet(PAINT, color, &P, mid - post / 2. + 0.008, b + low, mid + post / 2. - 0.008, b + high, None);
    }
    if !door && f.doors.iter().copied().any(|d| js::abs(z1 - d + f.door_width / 2.) < 0.01) {
        m.sheet(PAINT, color, &P, z1, b + 1.872, z1 + f.door_width, b + upper, None);
    }
}

/// Black joint and tread around the outside doors (61a-8gp04.jpg).
pub fn door_frame(m: &CoachMesh, f: &TrainSpec, o: f64, z: f64, height: f64) {
    if m.distant {
        return;
    }
    let side = js::sign(o);
    let face = side_at(o + side * 0.005);
    let b = f.floor;
    m.ring(RUBBER, rgb(0x15181a), &face, z, b + height / 2., f.door_width + 0.05, height + 0.05, 0.05, 0.028);
    m.box_(TRIM, rgb(0x4c4f50), [o + side * 0.014, b - 0.035, z], [0.028, 0.034, f.door_width + 0.09]);
    // A narrow gutter over the door, longer than it.
    m.box_(PAINT, rgb(0x7d6140), [o + side * 0.012, b + height + 0.065, z], [0.024, 0.02, f.door_width + 0.4]);
}

/// What the side has besides doors and windows: three lamps in the corner of the
/// band, the grille of a loudspeaker, the tag of the emergency cock and the number.
/// Read from 61a-8gp03.jpg and 1209 in 61a-8gp02.jpg, against the width and height
/// of the doors.
pub fn side_marks(m: &CoachMesh, f: &TrainSpec, o: f64, rear: bool) {
    let side = js::sign(o);
    let b = f.floor;
    let door = f.doors[0];
    let at = side_at(o + side * 0.006);
    if m.distant {
        return;
    }
    m.sticker(GLYPH, if rear { PLACARD.tail_number } else { PLACARD.number }, &at, door + 2.6, b + 0.28, -side * 0.44, 0.115);
    let z = -f.length / 2. + 0.48 + FRONT_LIGHT[0] - 0.27;
    let y = b + 1.62;
    m.box_(RUBBER, rgb(0x1b1a1b), [o + side * 0.01, y, z], [0.02, 0.24, 0.1]);
    for (k, c) in [(1., rgb(0x8e2a26)), (0., rgb(0xa06f2c)), (-1., rgb(0x3c5250))] {
        let y = y + k * 0.074;
        m.rod(GEL, c, [o + side * 0.02, y, z], [o + side * 0.036, y, z], 0.03, 12., 0.024, true);
    }
    let [z, y] = [door + 2.16, b + 1.89];
    m.sheet(PAINT, rgb(0x9a7b50), &at, z - 0.195, y - 0.073, z + 0.195, y + 0.073, None);
    let slot = side_at(o + side * 0.008);
    for i in js::range(0., 3.) {
        for j in js::range(0., 5.) {
            m.round(RUBBER, rgb(0x3c3025), &slot, z + (j - 2.) * 0.072, y + (i - 1.) * 0.042, 0.054, 0.017, 0.008, 2.);
        }
    }
    let [z, y] = [door + 1.98, b + 0.32];
    for (from, to, c) in [(-0.125, 0.125, rgb(0xe6e4dc)), (0.07, 0.125, rgb(0xb5392f)), (-0.125, -0.09, rgb(0x5a8f63))] {
        let face = side_at(o + side * if c == rgb(0xe6e4dc) { 0.006 } else { 0.0075 });
        m.sheet(PAINT, c, &face, z - 0.072, y + from, z + 0.072, y + to, None);
    }
}

/// Green and white sign beside the gangway.
fn wheelchair(m: &CoachMesh, x: f64, y: f64, z: f64) {
    if m.distant {
        return;
    }
    let side = js::sign(x);
    let (white, green) = (rgb(0xeef3ee), rgb(0x1f9460));
    m.round(PAINT, white, &side_at(x + side * 0.002), z, y, 0.235, 0.235, 0.022, 4.);
    m.ring(PAINT, green, &side_at(x + side * 0.004), z, y, 0.227, 0.227, 0.02, 0.008);
    // The figure faces the front of the picture on both sides.
    let P = side_at(x + side * 0.006);
    let at = |u: f64, v: f64| P(z - side * u, y + v);
    m.round(PAINT, green, &(|u: f64, v: f64| at(u, v)), -0.012, 0.074, 0.03, 0.03, 0.015, 4.);
    let r = 0.004;
    m.tube(PAINT, green, &[at(-0.012, 0.052), at(-0.006, 0.), at(0.036, -0.002), at(0.056, -0.054), at(0.076, -0.048)], r * 2., 5., false);
    m.tube(PAINT, green, &[at(-0.01, 0.03), at(0.034, 0.026)], r * 1.4, 5., false);
    let wheel: Vec<V> = js::range_to(0., 14.).map(|i| {
        let t = mix(1.9, 5.9, i / 14.);
        at(-0.004 + 0.052 * js::cos(t), -0.034 + 0.052 * js::sin(t))
    }).collect();
    m.tube(PAINT, green, &wheel, r * 1.4, 5., false);
}

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let [low, high] = BAND;
    window_band(m, f, x, z0, z1, BRONZE, low, high);
    if z1 > f.length / 2. - 0.3 {
        wheelchair(m, x + js::sign(x) * 0.003, f.floor + 1.39, z1 - 0.57);
    }
    if js::abs(z0 + f.length / 2. - 0.48) > 0.001 {
        return;
    }
    let P = side_at(x + js::sign(x) * 0.005);
    m.patch(
        PAINT,
        BRONZE,
        &(|u: f64, v: f64| {
            let z = mix(z0, z0 + 0.97, u);
            let y = low - (low - RIBBON[0]) * js::pow(1. - u, 2.);
            P(z, f.floor + mix(y, low, v))
        }),
        14.,
        1.,
    );
}
