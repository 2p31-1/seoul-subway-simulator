//! src/train/photo/KeX.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::util::*;
// AREX 1000 express, 1101/1801. The orange livery, cutaway skirt and
// exposed coupler follow the 1101 three-quarter view published at
// https://www.klook.com/ja/blog/how-to-ride-arex-south-korea/
// The front cutlines and glass proportions were estimated on the older
// blue 1801 in https://2427junction.com/koreaseoularex1000.html
// https://2427junction.com/61a-51002.jpg
// Side logo scale and roof transition estimated from the river crossing:
// https://www.expedia.com/Incheon-Yeongjong-Dong.dx6337939
// Dimensions other than the fleet envelope are photographic estimates.
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;

const ORANGE: f64 = rgb(0xff8d0c);
const BLUE: f64 = rgb(0x0754ba);
const IVORY: f64 = rgb(0xf5f7f5);
const MASK: f64 = rgb(0x101621);
const SEAL: f64 = rgb(0x0a1018);

const RIBBONS: [f64; 3] = [1.302, 1.432, 1.562];

// The open centre of the nose continues into a deep recess. The coupler
// and its lower terminal box stand clear of the face of the skirt.
fn pocket(m: &CoachMesh, F: Surface, front: f64) {
    let rim = rounded(0., 0.745, 1.44, 0.648, 0.101, 5.);
    let inside = flat_at(front + 0.026);
    let lip = rim.iter().copied().map(|[x, y]| F(x, y)).collect::<Vec<_>>();
    m.ring_with(PAINT, ORANGE, &F, 0., 0.745, 1.49, 0.698, 0.001, 0.025, &F, 0.101, 5.);
    m.loft(TRIM, rgb(0x2b211b), &lip, &rim.iter().copied().map(|[x, y]| inside(x, y)).collect::<Vec<_>>(), true);
    m.fill(RUBBER, rgb(0x11151a), &inside, &rim);
    let z = F(0., 0.841)[2] - 0.096;
    let length = front - z;
    m.box_(TRIM, rgb(0x454447), [0., 0.821, z + length / 2.], [0.298, 0.197, length]);
    m.box_(TRIM, rgb(0x302f2e), [0., 0.566, z + length / 2.], [0.313, 0.116, length]);
    m.housing(ALLOY, rgb(0x54565a), [0., 0.833, z + 0.081], [0.343, 0.326, 0.166], 0.042, 'z', 4.);
    m.housing(TRIM, rgb(0x353638), [0., 0.548, z + 0.033], [0.354, 0.158, 0.214], 0.026, 'z', 4.);
    m.round(RUBBER, rgb(0x17191c), &flat_at(z - 0.005), 0., 0.83, 0.27, 0.256, 0.035, 5.);
    m.rod(ALLOY, rgb(0x79756e), [-0.072, 0.819, z], [0.012, 0.813, z - 0.177], 0.077, 10., 0.026, true);
    m.rod(RUBBER, rgb(0x121618), [0.069, 0.834, z], [0.069, 0.834, z - 0.015], 0.045, 10., 0.045, true);
    // The skirt is cut open below the coupler.
    m.patch(RUBBER, rgb(0x0b0d10), &(|u: f64, v: f64| {
        let x = mix(-0.232, 0.232, u);
        let p = F(x, mix(0.236, 0.415, v));
        [p[0], p[1], p[2] - 0.004]
    }), 6., 2.);
    m.housing(TRIM, rgb(0x34373b), [0., 0.352, z + 0.07], [0.41, 0.1, 0.12], 0.02, 'z', 3.);
    if m.distant {
        return;
    }
    // Sockets high on the left of the recess, a warning mark at either end of the lower box.
    for [y, r] in [[0.9, 0.072], [0.69, 0.088]] {
        m.rod(TRIM, rgb(0x4d5054), [0.603, y, front], [0.603, y, front - 0.72], r, 14., r, true);
        m.rod(RUBBER, rgb(0x0f1113), [0.603, y, front - 0.72], [0.603, y, front - 0.727], r * 0.76, 14., r * 0.76, true);
    }
    for side in SIDES {
        let x = side * 0.096;
        m.tri(PAINT, rgb(0xf1c21c), [x - 0.026, 0.53, z - 0.079], [x + 0.026, 0.53, z - 0.079], [x, 0.576, z - 0.079]);
    }
    m.ring(CHROME, rgb(0x959286), &flat_at(z - 0.008), 0., 0.83, 0.269, 0.256, 0.041, 0.015);
    m.round(RUBBER, rgb(0x171b1d), &flat_at(z - 0.076), 0., 0.553, 0.291, 0.108, 0.021, 5.);
    for side in SIDES {
        for h in [0.706, 0.957] {
            m.rod(ALLOY, rgb(0xa6a498), [side * 0.137, h, z], [side * 0.137, h, z - 0.012], 0.013, 6., 0.013, true);
        }
        for h in [0.652, 0.879] {
            m.rod(TRIM, rgb(0x47484a), [side * 0.488, h, front], [side * 0.488, h, front - 0.161], 0.088, 12., 0.088, true);
            m.rod(RUBBER, rgb(0x242426), [side * 0.488, h, front - 0.163], [side * 0.488, h, front - 0.172], 0.061, 12., 0.061, true);
        }
        m.tube(
            RUBBER,
            rgb(0x1a1d1e),
            &[
                [side * 0.126, 0.619, z + 0.112],
                [side * 0.228, 0.535, z + 0.16],
                [side * 0.407, 0.486, z + 0.373],
                [side * 0.49, 0.513, front - 0.33],
                [side * 0.49, 0.641, front - 0.151],
            ],
            0.022,
            6.,
            false,
        );
        m.box_(ALLOY, rgb(0xa18b64), [side * 0.104, 0.551, z - 0.081], [0.056, 0.018, 0.014]);
    }
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let half = g.half;
    let front = g.front;
    let eave = g.eave;
    let cap = |x: f64| eave + (f.height - eave) * js::pow(js::max(0., 1. - js::pow(x / half, 2.)), 0.29);
    // A nearly upright lower skirt, raked upper moulding and a tightly
    // rounded return into the side wall. All trim follows the same surface.
    let at = |depth: f64| {
        move |x: f64, y: f64| {
            let q = js::abs(x) / half;
            let z = front - 1.05 + 0.122 * js::pow(js::max(0., 1.06 - y), 2.) + 0.201 * js::pow(js::max(0., y - 1.58), 2.);
            let rise = clamp((y - 3.29) / (cap(x) - 3.29), 0., 1.);
            let bend = 0.151 * q * q + 0.849 * (1. - js::sqrt(js::max(0., 1. - js::pow(q, 8.))));
            [x, y, mix(mix(z, front, rise * rise), front, bend) - depth]
        }
    };
    let F = at(0.);
    let n = if m.distant { 8. } else { 16. };
    let strip = |mat: Finish, color: f64, bottom: f64, top: f64, a: &dyn Fn(f64) -> f64, b: &dyn Fn(f64) -> f64, nu: f64, nv: f64, depth: f64| {
        let S = at(depth);
        m.patch(
            mat,
            color,
            &(|u: f64, v: f64| {
                let y = mix(bottom, top, v);
                S(mix(a(y), b(y), u), y)
            }),
            nu,
            nv,
        );
    };
    let sill = 2.006;
    let head = 3.064;
    // The glazed mask has a deep U at the bottom. Only the opening between
    // sill and header is transparent, with a single uninterrupted pane.
    let outline = |y: f64| 1.165 * js::sqrt(js::max(0.0001, 1. - js::pow(1. - clamp((y - 1.635) / 1.789, 0., 1.), 3.23)));
    let glass = |y: f64| outline(y) - 0.031;
    let heel = |x: f64| 0.234 + 0.139 * js::pow(x / half, 6.);
    m.patch(
        PAINT,
        ORANGE,
        &(|u: f64, v: f64| {
            let x = half * (2. * u - 1.);
            F(x, mix(heel(x), 0.396, v))
        }),
        2. * n,
        2.,
    );
    for d in SIDES {
        strip(PAINT, ORANGE, 0.396, 1.094, &(|_: f64| d * 0.745), &(|_: f64| d * half), n, 3., 0.);
    }
    pocket(m, &F, front);
    // Divided like the skirt below, which leaves no slit between the two.
    strip(PAINT, ORANGE, 1.094, sill, &(|_: f64| -0.745), &(|_: f64| 0.745), n, 7., 0.);
    for d in SIDES {
        strip(PAINT, ORANGE, 1.094, sill, &(|_: f64| d * 0.745), &(|_: f64| d * half), n, 7., 0.);
    }
    // The flat rim of the recess and the round face part along the top edge.
    strip(PAINT, ORANGE, 1.074, 1.112, &(|_: f64| -0.745), &(|_: f64| 0.745), n, 1., 0.004);
    strip(PAINT, MASK, 1.635, sill, &(|y: f64| -outline(y)), &outline, 2. * n, 10., 0.007);
    strip(PANE, rgb(0x263e51), sill, head, &(|y: f64| -glass(y)), &glass, 2. * n, 9., 0.);
    for d in SIDES {
        strip(PAINT, ORANGE, sill, head, &(|y: f64| d * outline(y)), &(|_: f64| d * half), n, 9., 0.);
        strip(RUBBER, SEAL, sill, head, &(|y: f64| d * glass(y)), &(|y: f64| d * outline(y)), 2., 9., 0.008);
        let S = at(0.012);
        // The hatch on the left, as seen from the platform, has its own pane.
        // A black post stands along its inner edge, both on the blue 1801 and
        // on the orange 1104. https://2427junction.com/61a-51002.jpg
        if d > 0. {
            strip(RUBBER, SEAL, sill, head, &(|_: f64| 0.535), &(|_: f64| 0.66), 3., 9., 0.004);
            strip(TRIM, rgb(0x3c424b), sill, head, &(|_: f64| 0.527), &(|_: f64| 0.538), 1., 9., 0.01);
        }
        if d > 0. && !m.distant {
            // The joint of the hatch goes on around the glass.
            let up = js::range_to(0., 8.).map(|i| mix(1.201, head, i / 8.));
            let mut joint: Vec<V> = up.map(|y| at(if y < sill { 0.012 } else { 0.004 })(js::max(1.16, outline(y) + 0.012), y)).collect();
            joint.push(S(1.177, head + 0.004));
            joint.push(S(0.532, head + 0.004));
            m.tube(RUBBER, rgb(0x2a1c14), &joint, 0.004, 5., false);
            let corner = F(0.557, 1.201);
            m.tube(
                RUBBER,
                rgb(0x754321),
                &[S(0.557, 1.994), S(0.557, 1.715), S(0.557, 1.415), [0.557, 1.201, corner[2] - 0.012], S(0.832, 1.201), S(1.16, 1.201)],
                0.004,
                6.,
                false,
            );
        }
        // The lower skirt curls up before the leading bogie.
        m.quad(
            PAINT,
            ORANGE,
            [d * half, heel(half), front],
            [d * half, 0.432, front + 0.44],
            [d * half, f.floor - 0.225, front + 0.993],
            [d * half, f.floor - 0.225, front],
            None,
            None,
            None,
        );
        if !m.distant {
            // Return the A-pillar lining into the cab. Mask the back of the
            // orange skin, leaving the full glass aperture clear.
            let inside = at(-0.055);
            m.patch(
                DESK,
                rgb(0x616368),
                &(|u: f64, v: f64| {
                    let y = mix(sill - 0.33, head + 0.29, v);
                    inside(d * mix(outline(clamp(y, sill, head)), half - 0.105, u), y)
                }),
                n,
                16.,
            );
            m.patch(
                DESK,
                rgb(0x5a5c62),
                &(|u: f64, v: f64| {
                    let y = mix(sill - 0.33, head + 0.29, v);
                    let x = d * (half - 0.105);
                    [x, y, mix(inside(x, y)[2], front + 0.016, u)]
                }),
                1.,
                16.,
            );
            m.patch(
                RUBBER,
                rgb(0x191d21),
                &(|u: f64, v: f64| {
                    let y = mix(sill, head, v);
                    at(-0.055 * u)(d * outline(y), y)
                }),
                1.,
                9.,
            );
        }
    }
    for y in [sill, head] {
        strip(RUBBER, SEAL, y - 0.019, y + 0.019, &(|q: f64| -outline(q)), &outline, 2. * n, 1., 0.012);
    }
    // Segmented crown meets the profile used by the shared roof.
    for [a, b, mat] in [[-half, -1.165, ORANGE], [-1.165, 1.165, MASK], [1.165, half, ORANGE]] {
        m.patch(
            PAINT,
            mat,
            &(|u: f64, v: f64| {
                let x = mix(a, b, u);
                F(x, mix(head, cap(x), v))
            }),
            n,
            7.,
        );
    }
    // Stop at the two tangent points with triangles, where the sill and
    // the rear edge of its underside meet.
    for j in js::range(-n, n) {
        let a = j * half / n;
        let b = (j + 1.) * half / n;
        let p = F(a, heel(a));
        let q = F(b, heel(b));
        let r = [b, heel(b), front];
        let s = [a, heel(a), front];
        if j == -n {
            m.tri(TRIM, rgb(0x4a392d), p, q, r);
        } else if j == n - 1. {
            m.tri(TRIM, rgb(0x4a392d), p, q, s);
        } else {
            m.quad(TRIM, rgb(0x4a392d), p, q, r, s, None, None, None);
        }
    }
    // Three pinstripes rising towards the sides. They share the columns of the orange
    // below: on the round corners a coarser strip would sink into it.
    for h in RIBBONS.iter().copied() {
        for [a, b] in [[-half, -0.745], [-0.745, 0.745], [0.745, half]] {
            m.patch(
                PAINT,
                IVORY,
                &(|u: f64, v: f64| {
                    let x = mix(a, b, u);
                    at(0.014)(x, h - 0.041 * js::pow(1. - js::pow(x / half, 2.), 4.) + 0.05 * v)
                }),
                n,
                1.,
            );
        }
    }
    for d in SIDES {
        let lens = |width: f64, height: f64, y: f64, x: f64, lift: f64, color: f64, mat: Finish| {
            m.round(mat, color, &at(lift), d * x, y, width, height, js::min(width, height) * 0.49, 4.);
        };
        // Swept-back dual optical pocket with an upper white projector
        // and a separate low horizontal red marker in the same housing.
        let form = |u: f64, v: f64, lift: f64| {
            let inner = 0.644 + 0.015 * v + 0.218 * v * v;
            let outer = 0.923 + 0.193 * v + 0.014 * js::sin(js::PI * v);
            at(lift)(d * mix(inner, outer, u), 1.424 + 0.465 * v + 0.025 * u)
        };
        for [margin, lift, color] in [[0., 0.022, rgb(0x151923)], [0.04, 0.027, rgb(0x404453)], [0.078, 0.033, rgb(0x1b202a)]] {
            m.patch(TRIM, color, &(|u: f64, v: f64| form(mix(margin, 1. - margin, u), mix(margin * 0.62, 1. - margin * 0.62, v), lift)), 5., 6.);
        }
        lens(0.214, 0.209, 1.757, 0.939, 0.046, rgb(0x92979e), CHROME);
        lens(0.183, 0.179, 1.757, 0.939, 0.052, rgb(0x393c44), RUBBER);
        lens(0.152, 0.146, 1.757, 0.939, 0.058, if rear { rgb(0x6e7880) } else { rgb(0xfff4d4) }, if rear { TRIM } else { LED });
        m.round(CHROME, rgb(0x939193), &at(0.042), d * 0.787, 1.538, 0.246, 0.128, 0.029, 3.);
        m.round(
            if rear { LIGHT } else { TRIM },
            if rear { rgb(0xff2431) } else { rgb(0x60202c) },
            &at(0.051),
            d * 0.787,
            1.538,
            0.209,
            0.091,
            0.023,
            3.,
        );
        if !m.distant {
            m.ring(CHROME, rgb(0xdbd1b9), &at(0.065), d * 0.939, 1.757, 0.159, 0.153, 0.076, 0.008);
            for s in [-1., 0., 1.] {
                m.box_(TRIM, rgb(0x632332), at(0.054)(d * (0.787 + 0.044 * s), 1.538), [0.005, 0.074, 0.003]);
            }
        }
    }
    // Dished logo, route indicator and bare-metal end number plates.
    let label = |rect: Rect, x: f64, y: f64, w: f64, h: f64, depth: f64, mat: Finish| {
        let [u, v, uw, vh] = rect;
        let S = at(depth);
        let steps = if m.distant { 4. } else { 12. };
        for i in js::range(0., steps) {
            let l = x + w * (0.5 - i / steps);
            let r = l - w / steps;
            m.card(mat, [u + uw * i / steps, v, uw / steps, vh], S(l, y + h / 2.), S(r, y + h / 2.), S(r, y - h / 2.), S(l, y - h / 2.));
        }
    };
    strip(TRIM, rgb(0x444955), 3.102, 3.461, &(|_: f64| -0.846), &(|_: f64| 0.846), n, 5., 0.011);
    strip(RUBBER, rgb(0x171c24), 3.119, 3.443, &(|_: f64| -0.828), &(|_: f64| 0.828), n, 5., 0.017);
    label(PLACARD.destination, 0., 3.282, 1.614, 0.289, 0.048, INK);
    label(PLACARD.operator, 0., 1.798, 0.724, 0.188, 0.027, STICKER);
    label(if rear { PLACARD.tail_number } else { PLACARD.number }, -0.892, 1.167, 0.441, 0.129, 0.023, STICKER);
    // A single windscreen wiper rests high on the left of the glass when
    // viewed from outside. Park it away from the driver's central sight line.
    let arm = at(0.045);
    m.wiper(arm(-0.28, 1.95), [arm(0.069, 2.123), arm(0.513, 2.794)], || {
        m.rod(TRIM, rgb(0x292b32), at(0.009)(-0.28, 1.95), arm(-0.28, 1.95), 0.047, 10., 0.047, true);
        m.tube(RUBBER, rgb(0x15191f), &[arm(-0.28, 1.95), arm(0.031, 2.227), arm(0.316, 2.463)], 0.015, 6., false);
        m.tube(TRIM, rgb(0x383a42), &[arm(-0.24, 1.931), arm(0.056, 2.179), arm(0.348, 2.452)], 0.009, 6., false);
        m.tube(RUBBER, rgb(0x17191c), &[arm(0.069, 2.123), arm(0.316, 2.463), arm(0.513, 2.794)], 0.012, 6., false);
    });
    // Bridge the 1 m extension to the existing cab and avoid a visible gap
    // below the windscreen when looking down along the console.
    m.patch(
        DESK,
        rgb(0x272a30),
        &(|u: f64, v: f64| {
            let x = (2. * u - 1.) * 1.354;
            [x, mix(sill - 0.023, 1.958, v), mix(F(x, sill)[2] + 0.006, front + 0.019, v)]
        }),
        2. * n,
        1.,
    );
    m.sheet(DESK, rgb(0x272a30), &flat_at(front + 0.009), -1.354, 0.927, 1.354, 1.958, None);
}

// The same side coordinates are used on fixed pockets and moving leaves.
// Never span the glazing, including when a door slides beneath its pocket.
pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, cab: bool) {
    let sign = js::sign(x);
    let door = js::abs(x) < f.width / 2. - 0.01;
    let opening = !door && f.doors.iter().copied().any(|z| js::abs((z0 + z1) * 0.5 - z) < 0.01);
    let floor = f.floor;
    let low = if door { floor + 0.014 } else { floor - 0.224 };
    let high = if opening { floor - 0.003 } else { floor + 0.812 };
    let S = |offset: f64| side_at(x + sign * offset);
    let split = |z: f64| {
        if cab { 1.01 + 0.69 * (z + 7.83) } else { high }
    };
    let line = |a: f64, b: f64| {
        // Split exactly at both intersections; a panel may run the full
        // twelve metres between doors, or only half a sliding leaf.
        let P = S(0.004);
        let lower = clamp((a - 1.01) / 0.69 - 7.83, z0, z1);
        let upper = clamp((b - 1.01) / 0.69 - 7.83, z0, z1);
        if !cab || z0 >= upper {
            m.sheet(PAINT, BLUE, &P, z0, a, z1, b, None);
            return;
        }
        if lower > z0 {
            m.sheet(PAINT, ORANGE, &P, z0, a, lower, b, None);
        }
        if upper > lower {
            let left = clamp(split(lower), a, b);
            let right = clamp(split(upper), a, b);
            m.quad(PAINT, BLUE, P(lower, a), P(upper, a), P(upper, right), P(lower, left), None, None, None);
            m.quad(PAINT, ORANGE, P(lower, left), P(upper, right), P(upper, b), P(lower, b), None, None, None);
        }
        if z1 > upper {
            m.sheet(PAINT, BLUE, &P, upper, a, z1, b, None);
        }
    };
    line(low, high);
    let top = if door {
        floor + 1.58
    } else if opening {
        floor + 1.876
    } else {
        floor + 1.741
    };
    let end = if door { floor + 1.859 } else { f.height - 0.252 };
    if top < end {
        let P = S(0.004);
        let crest = |z: f64| {
            if door {
                return if cab && z0 < 0. { top } else { end };
            }
            if !cab {
                return end;
            }
            let rise = clamp((z + 6.07) / 3.02, 0., 1.);
            let taper = clamp((z + 3.05) / 6.8, 0., 1.);
            js::max(top, 2.89 + 0.51 * (1. - js::pow(1. - rise, 2.)) + 0.098 * taper)
        };
        let cuts = if cab {
            [&[z0][..], &[-6.07, -5.31, -4.57, -3.81, -3.05, 3.75].into_iter().filter(|&z| z > z0 && z < z1).collect::<Vec<_>>()[..], &[z1][..]]
                .concat()
        } else {
            vec![z0, z1]
        };
        for j in js::range(1., cuts.len() as f64) {
            let a = cuts[(j - 1.) as usize];
            let b = cuts[j as usize];
            let p = crest(a);
            let q = crest(b);
            if p > top || q > top {
                m.quad(PAINT, IVORY, P(a, top), P(b, top), P(b, q), P(a, p), None, None, None);
            }
            if p < end || q < end {
                m.quad(PAINT, ORANGE, P(a, p), P(b, q), P(b, end), P(a, end), None, None, None);
            }
        }
    }
    if opening {
        return;
    }
    let ad = z0 < 0. && z1 > 0.;
    let ribbon = S(0.007);
    for h in RIBBONS.iter().copied() {
        if ad {
            m.sheet(PAINT, IVORY, &ribbon, z0, h, -2.25, h + 0.05, None);
            m.sheet(PAINT, IVORY, &ribbon, 2.25, h, z1, h + 0.05, None);
        } else {
            m.sheet(PAINT, IVORY, &ribbon, z0, h, z1, h + 0.05, None);
        }
    }
    if ad {
        m.sticker(GLYPH, PLACARD.service, &S(0.009), 0., 1.453, -sign * 4.36, 0.516);
    }
}
