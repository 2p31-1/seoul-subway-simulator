//! src/train/photo/K8.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// Hanjin 816–820, second batch. Proportions estimated against the 3.12 m shell.
// Front, emergency door, white pinstripe and skirt: https://2427junction.com/1802koreaseoul.jpg
// Side at Bokjeong: https://2427junction.com/1805koreaseoul.jpg
// Modern operator plate and paired optics on a related first-batch cab:
// https://images.k-wiki.kr/0/05/서교공_8호선_1차분.JPG
const PINK: f64 = rgb(0xcd205b);
const IVORY: f64 = rgb(0xf7f3ed);
const SEAL: f64 = rgb(0x12171c);
const METAL: f64 = rgb(0xc5c6c4);

const BANDS: [V; 3] = [[0.265, 0.408, PINK], [0.408, 0.443, IVORY], [0.443, 0.586, PINK]];

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let sheet = side_at(x + js::sign(x) * 0.004);
    for [lo, hi, color] in BANDS {
        m.sheet(PAINT, color, &sheet, z0, f.floor + lo, z1, f.floor + hi, None);
    }
}

// type Shell=(depth?:number)=>Surface

// The clear white reflector is inboard of the smaller red tail marker.
fn lamps<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, y: f64, rear: bool) {
    for d in SIDES {
        let x = d * 0.908;
        m.round(RUBBER, SEAL, &S(0.026), x, y, 0.565, 0.304, 0.057, 4.);
        m.ring_with(ALLOY, rgb(0x929796), &S(0.029), x, y, 0.548, 0.289, 0.047, 0.017, &S(0.068), js::max(0.001, 0.047 - 0.017), 5.);
        m.ring_with(CHROME, rgb(0xd3d8d6), &S(0.068), x, y, 0.514, 0.255, 0.031, 0.019, &S(0.07), js::max(0.001, 0.031 - 0.019), 5.);
        m.round(TRIM, rgb(0x292a28), &S(0.061), x, y, 0.478, 0.22, 0.023, 3.);
        for inner in [true, false] {
            let cx = x + d * (if inner { -0.108 } else { 0.108 });
            let on = inner != rear;
            let color = if inner {
                if on { rgb(0xffedbd) } else { rgb(0x667175) }
            } else if on {
                rgb(0xff251e)
            } else {
                rgb(0x411217)
            };
            m.ring_with(
                TRIM,
                if inner { rgb(0xabb4b1) } else { rgb(0x121718) },
                &S(0.065),
                cx,
                y,
                0.205,
                0.157,
                0.035,
                0.016,
                &S(0.069),
                js::max(0.001, 0.035 - 0.016),
                5.,
            );
            m.round(if on { if inner { LIGHT } else { LED } } else { ENAMEL }, color, &S(0.068), cx, y, 0.174, 0.126, 0.02, 4.);
            if !m.distant {
                for i in js::range_to(-3., 3.) {
                    let u = cx + i * 0.021;
                    m.sheet(ENAMEL, if inner { rgb(0xafaca2) } else { rgb(0x661117) }, &S(0.071), u - 0.0015, y - 0.05, u + 0.0015, y + 0.05, None);
                }
                m.round(if on { LED } else { TRIM }, if on { color } else { rgb(0x31363a) }, &S(0.074), cx, y, 0.061, 0.044, 0.022, 3.);
            }
        }
        if m.detailed {
            for side in SIDES {
                let k = y + side * 0.15;
                m.sheet(TRIM, rgb(0x63676b), &S(0.04), x - 0.133, k - 0.012, x + 0.133, k + 0.012, None);
                for u in [-0.107, 0.107] {
                    m.rod(CHROME, METAL, S(0.039)(x + u, k), S(0.046)(x + u, k), 0.007, 6., 0.007, true);
                }
            }
        }
    }
}

// The common drawhead occupies the middle recess. The skirt folds back on
// either side of it, with two downward sockets and a return behind the lip.
fn apron(m: &CoachMesh, f: &TrainSpec) {
    let z = -f.length / 2.;
    let b = f.floor - 0.225;
    let slope = |x: f64, y: f64| [x, y, z + 0.15 + 0.046 * x * x + 0.086 * (b - y)];
    let low = 0.19;
    let silver = rgb(0xdadbd8);
    m.sheet(ENAMEL, silver, &slope, -0.55, low, 0.55, 0.443, None);
    m.sheet(TRIM, rgb(0x282c30), &slope, -0.55, 0.443, 0.55, 0.471, None);
    for d in SIDES {
        let row = |y: f64, l: f64, r: f64| {
            vec![slope(d * l, y), slope(d * r, y), [d * (r + 0.065), y, z + 0.371 + 0.08 * (b - y)], [d * (r + 0.113), y, z + 0.78]]
        };
        let bottom = row(low, 0.55, 1.26);
        let lip = row(0.443, 0.55, 1.282);
        let corner = row(0.478, 0.593, 1.287);
        let top = row(b, 0.714, 1.334);
        m.loft(ENAMEL, silver, &bottom, &lip, false);
        m.loft(ENAMEL, silver, &lip, &corner, false);
        m.loft(ENAMEL, silver, &corner, &top, false);
        let edge = [lip[0], corner[0], top[0]];
        m.loft(TRIM, rgb(0x43464a), &edge, &edge.iter().copied().map(|[x, y, v]| [x, y, v + 0.105]).collect::<Vec<_>>(), false);
        let x = d * 0.956;
        let face = |u: f64, v: f64| {
            let [a, h, q] = slope(u, v);
            [a, h, q - 0.009]
        };
        m.round(RUBBER, rgb(0x0c1016), &face, x, b - 0.109, 0.203, 0.215, 0.018, 3.);
        m.rod(TRIM, rgb(0x393e42), face(x, b - 0.119), [x, b - 0.119, z + 0.159], 0.058, 8., 0.048, true);
        m.rod(RUBBER, rgb(0x111519), [x, b - 0.119, z + 0.16], [x, b - 0.119, z + 0.148], 0.029, 8., 0.029, true);
        if !m.distant {
            m.box_(TRIM, rgb(0x54585d), [d * 0.451, 0.792, z + 0.168], [0.158, 0.217, 0.117]);
            m.tube(
                RUBBER,
                rgb(0x24272a),
                &[
                    [d * 0.412, 0.82, z + 0.082],
                    [d * 0.411, 0.639, z + 0.051],
                    [d * 0.376, 0.573, z + 0.033],
                    [d * 0.263, 0.562, z + 0.015],
                    [d * 0.206, 0.653, z + 0.001],
                ],
                0.021,
                7.,
                false,
            );
            m.box_(ALLOY, rgb(0x989b96), [d * 0.451, 0.77, z + 0.101], [0.084, 0.109, 0.028]);
            m.rod(RUBBER, SEAL, [d * 0.451, 0.77, z + 0.099], [d * 0.451, 0.77, z + 0.079], 0.031, 8., 0.031, true);
        }
    }
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let h = g.half;
    let b = f.floor;
    let base = b - 0.225;
    let sill = b + 0.944;
    let cap = |x: f64| g.eave + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
    let upper = |x: f64| cap(x) - 0.106 - 0.041 * js::pow(x / h, 8.);
    let edge = |x: f64, y: f64| {
        let corner = js::max(0., (js::abs(x) - h + 0.263) / 0.263);
        -f.length / 2.
            + 0.116
            + 0.069 * js::pow(x / h, 2.)
            + 0.226 * (1. - js::sqrt(js::max(0., 1. - corner * corner)))
            + 0.024 * js::pow((y - b) / 2.6, 2.)
    };
    let S = |depth: f64| move |x: f64, y: f64| [x, y, edge(x, y) - depth];
    let panel = |finish: Finish, color: f64, l: f64, r: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, depth: f64, n: f64| {
        let p = S(depth);
        m.patch(
            finish,
            color,
            &(|u: f64, v: f64| {
                let x = mix(l, r, u);
                p(x, mix(lo(x), hi(x), v))
            }),
            if m.distant { js::ceil(n / 2.) } else { n },
            2.,
        );
    };
    // Rolled roof edge and quarter returns share the shell's roof profile.
    let ribs = if m.detailed { 32. } else { 14. };
    m.patch(
        ALLOY,
        METAL,
        &(|u: f64, v: f64| {
            let x = h * js::sin((u - 0.5) * js::PI);
            S(0.)(x, mix(upper(x) - 0.008, cap(x), v))
        }),
        ribs,
        2.,
    );
    m.patch(
        ALLOY,
        METAL,
        &(|u: f64, v: f64| {
            let x = h * js::sin(js::PI * (u - 0.5));
            let y = cap(x);
            [x, y, mix(edge(x, y), g.front, v)]
        }),
        ribs,
        2.,
    );
    panel(ALLOY, METAL, -h, h, &|_: f64| b - 0.063, &|_: f64| sill, 0., 52.);
    panel(RUBBER, rgb(0x343637), -h, h, &|_: f64| b - 0.077, &|_: f64| b - 0.063, 0., 42.);
    panel(ALLOY, rgb(0xbabdbd), -h, h, &|_: f64| base, &|_: f64| b - 0.077, 0., 48.);
    for d in SIDES {
        let side = |z: f64, y: f64| [d * h, y, z];
        m.patch(
            ALLOY,
            METAL,
            &(|u: f64, v: f64| {
                let y = mix(base, g.eave, v);
                side(mix(edge(h, y), g.front, u), y)
            }),
            1.,
            4.,
        );
        for [lo, hi, c] in BANDS {
            m.sheet(PAINT, c, &side_at(d * (h + 0.004)), edge(h, b + lo) - 0.006, b + lo, g.front, b + hi, None);
        }
        panel(ALLOY, METAL, d * (h - 0.044), d * h, &|_: f64| sill, &upper, 0., 6.);
    }
    // Three separate apertures. A wide driver's pane, a narrow escape-door
    // pane and a wrapped corner light sit in the second batch's black reveal.
    let split = -0.635;
    let post = -1.237;
    for [l, r, n] in [[-h + 0.044, post, 10.], [post, split, 12.], [split, h - 0.044, 36.]] {
        let a = l + 0.027;
        let z = r - 0.027;
        panel(RUBBER, SEAL, l, a, &|_: f64| sill, &upper, 0., 3.);
        panel(RUBBER, SEAL, z, r, &|_: f64| sill, &upper, 0., 3.);
        panel(RUBBER, SEAL, a, z, &|_: f64| sill, &|_: f64| sill + 0.032, 0., n);
        let head = |x: f64| upper(x) - 0.03;
        panel(RUBBER, SEAL, a, z, &head, &upper, 0., n);
        panel(PANE, rgb(0x263747), a, z, &|_: f64| sill + 0.032, &head, 0., n);
    }
    panel(RUBBER, rgb(0x181c22), split + 0.029, h - 0.138, &(|x: f64| upper(x) - 0.322), &(|x: f64| upper(x) - 0.038), -0.021, 30.);
    // Header signs follow the bowed glass. Face the atlas towards -Z.
    let print = |rect: Rect, x: f64, y: f64, w: f64, height: f64, depth: f64, style: Finish| {
        let p = S(depth);
        let [u, v, du, dv] = rect;
        let n = 6.;
        for i in js::range(0., n) {
            let l = x + w * (0.5 - i / n);
            let r = l - w / n;
            m.card(
                style,
                [u + du * i / n, v, du / n, dv],
                p(l, y + height / 2.),
                p(r, y + height / 2.),
                p(r, y - height / 2.),
                p(l, y - height / 2.),
            );
        }
    };
    print(PLACARD.destination, 0.016, f.height - 0.285, 0.818, 0.192, 0.009, INK);
    print(PLACARD.service, 0.923, f.height - 0.326, 0.443, 0.181, 0.009, INK);
    print(PLACARD.operator, 0.02, b + 0.75, 0.464, 0.152, 0.01, INK);
    print(if rear { PLACARD.tail_number } else { PLACARD.number }, 0.926, b + 0.093, if rear { 0.658 } else { 0.444 }, 0.141, 0.011, GLYPH);
    let ribbon = S(0.008);
    for [lo, hi, c] in BANDS {
        panel(PAINT, c, 0.594, h, &|_: f64| b + lo, &|_: f64| b + hi, 0.008, 25.);
        m.patch(
            PAINT,
            c,
            &(|u: f64, v: f64| {
                let level = mix(lo, hi, v);
                let corner = js::max(0., js::abs(level - 0.4255) - 0.1065);
                ribbon(mix(0.594 - js::sqrt(js::max(0., js::pow(0.054, 2.) - js::pow(corner, 2.))), 0.594, u), b + level)
            }),
            1.,
            8.,
        );
        panel(PAINT, c, -h, split, &|_: f64| b + lo, &|_: f64| b + hi, 0.008, 25.);
        m.patch(
            PAINT,
            c,
            &(|u: f64, v: f64| {
                let level = mix(lo, hi, v);
                let along = (level - BANDS[0][0]) / (BANDS[2][1] - BANDS[0][0]);
                let x = mix(-0.189 + 0.776 * along, split, u);
                ribbon(x, b + mix(-0.058, level, u * (2. - u)))
            }),
            20.,
            2.,
        );
    }
    for x in [post, split] {
        panel(RUBBER, SEAL, x - 0.005, x + 0.005, &|_: f64| b - 0.065, &|_: f64| sill, 0.013, 1.);
    }
    lamps(m, &S, b + 0.4255, rear);
    // Low parked arm stays below the horizontal sightline from the desk.
    let pivot = S(0.067)(0.744, sill - 0.101);
    m.wiper(pivot, [S(0.043)(-0.12, sill + 0.102), S(0.043)(0.52, sill + 0.154)], || {
        m.rod(RUBBER, SEAL, S(0.001)(0.744, sill - 0.101), pivot, 0.033, 9., 0.026, true);
        m.tube(TRIM, rgb(0x191e23), &[pivot, S(0.078)(0.374, sill + 0.092), S(0.071)(0.15, sill + 0.136)], 0.011, 6., false);
        m.tube(RUBBER, rgb(0x11151a), &[S(0.043)(-0.12, sill + 0.102), S(0.043)(0.15, sill + 0.136), S(0.043)(0.52, sill + 0.154)], 0.013, 6., false);
        if !m.distant {
            m.tube(TRIM, rgb(0x23282d), &[S(0.054)(-0.054, sill + 0.111), S(0.074)(0.15, sill + 0.136), S(0.057)(0.437, sill + 0.152)], 0.007, 6., false);
            m.rod(CHROME, rgb(0x828381), pivot, S(0.075)(0.744, sill - 0.101), 0.012, 6., 0.012, true);
        }
    });
    apron(m, f);
}
