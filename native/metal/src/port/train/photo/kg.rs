//! src/train/photo/Kg.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::util::*;
// Shinbundang D000. The proportions below are visual estimates, in metres.
// D109 and D112 (forward), D111 (tail lights and central rescue door)
// https://2427junction.com/koreaseouldxld1.html
// D103 at Gwanggyo and the two side bands with slanted DX LINE lettering
// https://ameblo.jp/h916-kibiexp31/entry-12489042954.html
// D005, D008 and D007 at the depot, showing the lower coupling pockets
// https://kojects.com/2016/04/27/construction-on-northern-sinbundang-line-extension-to-begin-in-august/
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;

const CRIMSON: f64 = rgb(0xb91b35);
const SILVER: f64 = rgb(0xd7d8d6);
const MASK: f64 = rgb(0x151b24);
const SEAL: f64 = rgb(0x0d1016);

// Small strokes in the existing paint mesh; the wordmark moves with its panel.
fn wordmark(m: &CoachMesh, S: Surface) {
    let stroke = |x: f64, y: f64, u: f64, v: f64, w: f64| {
        let len = js::hypot(&[u - x, v - y]);
        let a = (v - y) * w / (2. * len);
        let b = (x - u) * w / (2. * len);
        m.quad(PAINT, rgb(0xfffaf0), S(x + a, y + b), S(u + a, v + b), S(u - a, v - b), S(x - a, y - b), None, None, None);
    };
    stroke(0., 0., 0., 1., 0.2);
    for y in [0., 1.] {
        stroke(-0.14, y, 0.33, y, 0.133);
    }
    stroke(0.33, 0., 0.55, 0.18, 0.158);
    stroke(0.55, 0.18, 0.55, 0.82, 0.186);
    stroke(0.55, 0.82, 0.33, 1., 0.158);
    stroke(0.762, 0., 1.422, 1., 0.136);
    stroke(0.744, 1., 1.402, 0., 0.233);
    for x in [1.58, 2.11, 2.34, 2.83, 3.07] {
        stroke(x, 0., x, 0.77, 0.11);
    }
    stroke(2.34, 0.77, 2.83, 0., 0.107);
    stroke(1.56, 0., 1.956, 0., 0.111);
    for y in [0., 0.385, 0.77] {
        stroke(3.06, y, 3.502, y, 0.108);
    }
}

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let s = js::sign(x);
    let b = f.floor;
    let wall = js::abs(x) > f.width / 2. - 0.01;
    let S = side_at(x + s * 0.004);
    m.sheet(PAINT, CRIMSON, &S, z0, b + 0.271, z1, b + 0.633, None);
    m.sheet(PAINT, CRIMSON, &S, z0, b + 0.172, z1, b + 0.222, None);
    if !wall {
        return;
    }
    // The stripe callback also runs for movable leaves. Keep the roof stripe
    // fixed on the shell above the pockets and the door openings.
    let eave = f.height - 0.251;
    m.sheet(PAINT, CRIMSON, &S, z0, eave - 0.155, z1, eave - 0.021, None);
    if f.doors.iter().copied().any(|d| js::abs(z1 + f.door_width / 2. - d) < 0.001) {
        m.sheet(PAINT, CRIMSON, &S, z1, eave - 0.155, z1 + f.door_width, eave - 0.021, None);
    }
    if z1 > f.length / 2. - 0.25 && !m.distant {
        m.sticker(INK, PLACARD.operator, &side_at(x + s * 0.008), z1 - 0.759, b - 0.013, -s * 1.176, 0.257);
    }
    if m.distant || z1 - z0 < 2.8 {
        return;
    }
    let mid = (z0 + z1) / 2.;
    wordmark(m, &(|u: f64, v: f64| [x + s * 0.008, b + 0.324 + 0.239 * v, mid - s * ((u - 1.75) * 0.267 + 0.052 * v)]));
}

fn coupler(m: &CoachMesh, z: f64) {
    let y = 0.801;
    m.box_(RUBBER, rgb(0x101518), [0., 0.634, z + 0.456], [0.936, 0.815, 0.132]);
    m.rod(TRIM, rgb(0x424347), [0., y, z + 0.457], [0., y, z + 0.019], 0.147, 12., 0.147, true);
    m.housing(TRIM, rgb(0x4c5052), [0., y, z - 0.019], [0.431, 0.291, 0.232], 0.043, 'z', 4.);
    m.housing(ALLOY, rgb(0x888787), [0., y, z - 0.128], [0.369, 0.277, 0.047], 0.044, 'z', 4.);
    m.housing(RUBBER, rgb(0x15191c), [0., y, z - 0.159], [0.268, 0.208, 0.021], 0.033, 'z', 4.);
    m.rod(TRIM, rgb(0x686866), [-0.066, y, z - 0.157], [0.028, y - 0.034, z - 0.294], 0.074, 10., 0.043, true);
    m.box_(CHROME, rgb(0xa2a3a0), [0.078, y + 0.031, z - 0.177], [0.071, 0.072, 0.06]);
    m.box_(TRIM, rgb(0x47484b), [0., 0.567, z + 0.029], [0.214, 0.196, 0.153]);
    m.housing(TRIM, rgb(0x383c44), [0., 0.481, z - 0.04], [0.388, 0.156, 0.235], 0.027, 'z', 4.);
    for s in SIDES {
        m.box_(PAINT, rgb(0xdbc152), [s * 0.135, 0.48, z - 0.161], [0.039, 0.038, 0.011]);
        if m.distant {
            continue;
        }
        for k in SIDES {
            m.rod(CHROME, rgb(0xc3c1b8), [s * 0.156, y + k * 0.103, z - 0.15], [s * 0.156, y + k * 0.103, z - 0.164], 0.012, 6., 0.012, true);
        }
        m.tube(
            RUBBER,
            rgb(0x242428),
            &[
                [s * 0.344, 0.942, z + 0.207],
                [s * 0.341, 0.553, z + 0.166],
                [s * 0.261, 0.361, z + 0.089],
                [s * 0.174, 0.336, z + 0.052],
                [s * 0.124, 0.461, z + 0.03],
            ],
            0.021,
            6.,
            false,
        );
    }
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let h = g.half;
    let eave = g.eave;
    let front = g.front;
    let z = -f.length / 2.;
    let edge = |x: f64| eave + (f.height - eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
    // Bowed lower cowl, swept upper glazing and a small-radius return into the
    // roof. The same surface maps the aperture edges, gaskets and paint lines.
    let shell = |depth: f64| {
        move |x: f64, y: f64| {
            let r = js::abs(x / h);
            let round = 0.29 * r * r + 0.71 * (1. - js::sqrt(js::max(0., 1. - js::pow(r, 8.))));
            let rake = 0.115 + 0.139 * js::pow((y - 1.49) / 2., 2.) + 0.176 * js::pow(clamp((0.91 - y) / 0.694, 0., 1.), 2.);
            let crown = clamp((y - 3.364) / js::max(0.06, edge(x) - 3.364), 0., 1.);
            let taper = 0.155 * js::pow(clamp((0.925 - y) / 0.674, 0., 1.), 2.) * js::pow(r, 4.);
            [x - js::sign(x) * taper, y, mix(mix(z + rake, front, round), front, crown * crown) - depth]
        }
    };
    let strip = |mat: Finish, color: f64, a: f64, v: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, n: f64, k: f64, depth: f64| {
        let S = shell(depth);
        m.patch(
            mat,
            color,
            &(|s: f64, t: f64| {
                let x = mix(a, v, s);
                S(x, mix(lo(x), hi(x), t))
            }),
            if m.distant { js::max(1., js::ceil(n / 2.)) } else { n },
            if m.distant { js::max(1., js::ceil(k / 2.)) } else { k },
        );
    };
    let wave = |x: f64| {
        let t = clamp((js::abs(x) - 0.755) / 0.602, 0., 1.);
        1.613 + 0.105 * x * x + 0.232 * t * t * (3. - 2. * t)
    };
    let cut = 0.421;
    let width = 1.311;
    let door = 0.553;
    let base = |x: f64| 1.337 + 0.081 * js::pow(x / h, 2.) - 0.096 * clamp((js::abs(x) - width) / (h - width), 0., 1.);
    let F = shell(0.);
    let S = shell(0.012);
    coupler(m, z);
    strip(ALLOY, SILVER, -h, h, &|_: f64| 1.052, &base, 40., 3., 0.);
    strip(PAINT, CRIMSON, -width, width, &base, &(|x: f64| wave(x) - 0.186), 36., 2., 0.);
    strip(PAINT, rgb(0xf1eeea), -width, width, &(|x: f64| wave(x) - 0.186), &wave, 36., 2., 0.);
    for d in SIDES {
        // Lower skirt halves enclose the exposed drawbar without bridging the gap.
        strip(TRIM, rgb(0x85898c), d * cut, d * h, &|_: f64| 0.251, &|_: f64| 0.889, 17., 6., 0.);
        strip(ALLOY, SILVER, d * cut, d * h, &|_: f64| 0.889, &|_: f64| 1.052, 17., 2., 0.);
        strip(RUBBER, SEAL, d * cut, d * h, &|_: f64| 0.887, &|_: f64| 0.898, 17., 1., 0.005);
        m.patch(
            TRIM,
            rgb(0x333739),
            &(|u: f64, v: f64| {
                let y = mix(0.252, 1.052, v);
                let q = F(d * cut, y);
                [q[0], y, mix(q[2], front, u)]
            }),
            1.,
            6.,
        );
        m.patch(
            TRIM,
            rgb(0x595b60),
            &(|u: f64, v: f64| {
                let x = d * mix(cut, h, u);
                let q = F(x, 0.251);
                [q[0], q[1], mix(q[2], front, v)]
            }),
            15.,
            1.,
        );
        m.patch(
            TRIM,
            rgb(0x82868a),
            &(|u: f64, v: f64| {
                let y = mix(0.251, 0.925, v);
                let q = F(d * h, y);
                [q[0], y, mix(front, front + 0.271 + 0.663 * v, u)]
            }),
            1.,
            7.,
        );
        strip(ALLOY, rgb(0xb4b5b1), d * 0.47, d * 1.283, &|_: f64| 0.249, &|_: f64| 0.306, 9., 1., 0.012);
        strip(RUBBER, rgb(0x35393d), d * 0.614, d * 1.36, &|_: f64| 0.389, &|_: f64| 0.434, 10., 1., 0.013);
        m.round(RUBBER, SEAL, &S, d * 0.989, 0.761, 0.237, 0.299, 0.098, 4.);
        m.round(CHROME, rgb(0x7e8287), &shell(0.022), d * 0.989, 0.731, 0.116, 0.116, 0.058, 4.);
        m.round(TRIM, rgb(0x39434a), &shell(0.031), d * 0.989, 0.731, 0.081, 0.081, 0.04, 3.);
        m.round(RUBBER, rgb(0x181f22), &S, d * 1.193, 0.991, 0.233, 0.146, 0.013, 2.);
        for j in js::range(0., 3.) {
            m.sheet(TRIM, rgb(0x606469), &shell(0.022), d * 1.084, 0.936 + j * 0.045, d * 1.302, 0.953 + j * 0.045, None);
        }
        // Crimson cheek sweeping over the cab roof, separated by the ivory eyebrow.
        strip(PAINT, CRIMSON, d * width, d * h, &base, &edge, 13., 12., 0.);
        strip(PAINT, rgb(0xe9e8e1), d * width, d * h, &(|x: f64| base(x) + 0.05), &(|x: f64| base(x) + 0.099), 13., 1., 0.006);
        strip(PAINT, MASK, d * 0.491, d * 0.605, &wave, &edge, 4., 11., 0.);
        strip(PAINT, MASK, d * 0.605, d * width, &wave, &|_: f64| 2.026, 13., 3., 0.);
        strip(PAINT, MASK, d * 1.263, d * width, &|_: f64| 2.026, &|_: f64| 3.063, 2., 6., 0.);
        strip(PANE, rgb(0x263948), d * 0.605, d * 1.263, &|_: f64| 2.026, &|_: f64| 3.063, 11., 7., 0.);
        strip(PAINT, MASK, d * 0.605, d * width, &|_: f64| 3.063, &edge, 12., 6., 0.);
        // Cover the interior join where the warped crown meets the straight
        // edge of the pillar. The liner stops above the glass.
        for x in [0.491, 0.605, width] {
            strip(RUBBER, MASK, d * (x - 0.021), d * (x + 0.021), &|_: f64| 3.088, &edge, 2., 7., -0.012);
        }
        m.ring(RUBBER, SEAL, &S, d * 0.934, 2.544, 0.686, 1.066, 0.024, 0.017);
        m.ring(TRIM, rgb(0x424953), &S, d * 0.917, 3.232, 0.637, 0.27, 0.024, 0.018);
    }
    strip(PAINT, MASK, -0.491, 0.491, &wave, &|_: f64| 2.009, 16., 3., 0.);
    strip(PANE, rgb(0x243644), -0.491, 0.491, &|_: f64| 2.009, &|_: f64| 3.092, 14., 7., 0.);
    strip(PAINT, MASK, -0.491, 0.491, &|_: f64| 3.092, &edge, 14., 7., 0.);
    m.ring(RUBBER, SEAL, &S, 0., 2.55, 1.016, 1.126, 0.047, 0.021);
    for d in SIDES {
        strip(RUBBER, rgb(0x05080b), d * (door - 0.008), d * (door + 0.008), &|_: f64| 1.337, &|_: f64| 3.378, 1., 14., 0.013);
        m.tube(
            RUBBER,
            SEAL,
            &[S(d * door, 1.35), S(d * door, 1.18), S(d * 0.613, 1.18), S(d * 0.613, 1.102), S(d * cut, 1.102), S(d * cut, 1.052)],
            0.008,
            5.,
            false,
        );
        m.box_(ALLOY, rgb(0x999a94), S(d * 0.553, 1.26), [0.052, 0.145, 0.047]);
    }
    strip(RUBBER, SEAL, -door, door, &|_: f64| 3.371, &|_: f64| 3.39, 16., 1., 0.014);
    strip(TRIM, rgb(0x9ea3a4), -0.519, 0.519, &|_: f64| 1.136, &|_: f64| 1.329, 12., 2., 0.009);
    strip(RUBBER, SEAL, -cut, cut, &|_: f64| 1.041, &|_: f64| 1.062, 12., 1., 0.008);
    let label = |rect: Rect, x: f64, y: f64, w: f64, height: f64, mat: Finish| {
        let [a, b, u, v] = rect;
        let B = shell(0.034);
        for i in js::range(0., 8.) {
            let l = x + w * (0.5 - i / 8.);
            let r = l - w / 8.;
            m.card(mat, [a + u * i / 8., b, u / 8., v], B(l, y + height / 2.), B(r, y + height / 2.), B(r, y - height / 2.), B(l, y - height / 2.));
        }
    };
    label(PLACARD.destination, -0.917, 3.232, 0.597, 0.217, INK);
    label(PLACARD.service, 0.917, 3.232, 0.553, 0.218, INK);
    label(if rear { PLACARD.tail_number } else { PLACARD.number }, 0., 1.235, 0.578, 0.151, GLYPH);
    m.round(PAINT, CRIMSON, &S, 0., 1.521, 0.169, 0.168, 0.007, 2.);
    label(PLACARD.emblem, 0., 1.521, 0.143, 0.143, INK);
    // Single central lens in the rescue door, above the DX plate.
    m.round(RUBBER, SEAL, &S, 0., 1.852, 0.237, 0.237, 0.118, 5.);
    m.round(CHROME, rgb(0x70727b), &shell(0.026), 0., 1.852, 0.168, 0.168, 0.084, 5.);
    m.round(TRIM, rgb(0x192535), &shell(0.033), 0., 1.852, 0.147, 0.147, 0.073, 5.);
    m.round(CHROME, rgb(0xc0c4c7), &shell(0.037), -0.023, 1.877, 0.043, 0.037, 0.018, 3.);
    for d in SIDES {
        let x = d * 1.162;
        let y = 1.566;
        m.round(TRIM, rgb(0x731327), &S, x, y, 0.32, 0.32, 0.16, 6.);
        m.round(CHROME, rgb(0x999b97), &shell(0.021), x, y, 0.282, 0.282, 0.141, 6.);
        m.round(RUBBER, SEAL, &shell(0.028), x, y, 0.259, 0.259, 0.129, 6.);
        for i in js::range(0., 7.) {
            let a = i * js::PI / 3.;
            let r = if i == 6. { 0. } else { 0.068 };
            m.round(
                if rear { TRIM } else { LED },
                if rear { rgb(0x596068) } else { rgb(0xfffcf5) },
                &shell(0.04),
                x + r * js::cos(a),
                y + r * js::sin(a),
                0.058,
                0.058,
                0.029,
                3.,
            );
        }
        m.round(TRIM, rgb(0x81122a), &S, d * 0.794, 1.466, 0.224, 0.104, 0.024, 3.);
        m.round(
            if rear { LIGHT } else { PAINT },
            if rear { rgb(0xff1820) } else { rgb(0x78232a) },
            &shell(0.022),
            d * 0.794,
            1.466,
            0.171,
            0.064,
            0.013,
            2.,
        );
        // Paired parallel arms and parked blades leave the centre pane clear.
        let pivot = shell(0.033)(d * 0.861, 1.973);
        let links = [0., 0.041].map(|k| [shell(0.035)(d * (0.861 + k), 1.973), shell(0.042)(d * (1.174 + k), 2.602)]);
        m.upright_wiper(&links, [shell(0.041)(d * 1.123, 2.171), shell(0.041)(d * 1.245, 2.879)], || {
            m.rod(TRIM, rgb(0x212327), F(d * 0.861, 1.973), pivot, 0.036, 8., 0.036, true);
            for k in [0., 0.041] {
                m.rod(RUBBER, SEAL, shell(0.035)(d * (0.861 + k), 1.973), shell(0.042)(d * (1.174 + k), 2.602), 0.009, 5., 0.009, true);
            }
            let mut blade: Vec<V> = vec![];
            for j in js::range_to(0., 6.) {
                blade.push(shell(0.041)(d * (1.123 + 0.122 * j / 6.), 2.171 + j * 0.118));
            }
            m.tube(RUBBER, SEAL, &blade, 0.013, 5., false);
        });
    }
}
