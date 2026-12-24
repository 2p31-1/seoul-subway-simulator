//! src/train/photo/Kc.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// 321017 at the head of set 17, original red and blue door panels:
// https://commons.wikimedia.org/wiki/File:Korail_EMU321000_17th.JPG
// The less oblique 321916 gives the relative glazing, lamp and skirt profiles:
// https://commons.wikimedia.org/wiki/File:Korail_EMU_Class_321000_Front.jpg
// Escape-door reveal and coupler depth on the opposite side:
// https://commons.wikimedia.org/wiki/File:Korail_321921_at_Seobinggo_Station.jpg
// Dimensions below are estimates fitted to the simulator's shell and rail datum.
const BLUE: f64 = rgb(0x2151a3);
const RED: f64 = rgb(0xd54450);
const SEAL: f64 = rgb(0x11161c);
const MASK: f64 = rgb(0x1b222e);

const SILVER: Finish = Finish::new([0.39, 0.29, 0.052, 1.]);

// type Skin=(depth?:number)=>Surface

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let s = js::sign(x);
    let b = f.floor;
    let D = f.door_width;
    let skin = side_at(x + s * 0.003);
    let mid = (z0 + z1) / 2.;
    if js::abs(x) < f.width / 2. - 0.02 {
        // These strips inherit the displacement of the individual sliding
        // leaf. Leave the clear opening and its rubber reveal untouched.
        m.sheet(PAINT, BLUE, &skin, z0, b + 0.017, z1, b + 0.628, None);
        m.sheet(PAINT, RED, &skin, z0, b + 0.628, z1, b + 0.773, None);
        m.sheet(PAINT, RED, &skin, z0, b + 1.728, z1, b + 1.861, None);
        let jamb = (z1 - z0 - js::min(0.565, D / 2. - 0.15)) / 2. - 0.005;
        for [a, z] in [[z0, z0 + jamb], [z1 - jamb, z1]] {
            m.sheet(PAINT, RED, &skin, a, b + 0.773, z, b + 1.728, None);
        }
        return;
    }
    // The red rectangle above a door belongs to the fixed lintel. Emit
    // each lintel only from the passenger bay immediately to its left.
    let eave = f.height - 0.251;
    if f.doors.iter().copied().any(|d| js::abs(d - D / 2. - z1) < 0.001) {
        m.sheet(PAINT, RED, &skin, z1, b + 1.87, z1 + D, eave - 0.043, None);
        m.sheet(PAINT, BLUE, &skin, z1, b - 0.163, z1 + D, b - 0.093, None);
        for y in [eave - 0.241, eave - 0.091] {
            m.box_(ALLOY, rgb(0xd2d2cd), [x + s * 0.007, y, z1 + D * 0.5], [0.013, 0.018, D]);
        }
    }
    let cab = js::abs(z0 + f.length / 2. - 0.48) < 0.005;
    if cab {
        m.box_(TRIM, rgb(0x5c5f61), [x + s * 0.004, b + 1.044, z1 - 0.012], [0.009, 2.484, 0.012]);
        return;
    }
    for y in [b - 0.058, b + 0.148, b + 0.354, eave - 0.241, eave - 0.091] {
        m.box_(ALLOY, rgb(0xd2d2cd), [x + s * 0.006, y, mid], [0.014, 0.02, z1 - z0]);
        if m.detailed {
            m.box_(TRIM, rgb(0x787979), [x + s * 0.006, y - 0.013, mid], [0.009, 0.006, z1 - z0]);
        }
    }
    if js::abs(z0 - f.doors[0] - D / 2.) < 0.001 {
        m.sticker(DARK_GLYPH, PLACARD.operator, &side_at(x + s * 0.016), mid, b + 0.261, -s * 0.732, 0.178);
    }
}

fn plate(m: &CoachMesh, mat: Finish, rect: Rect, skin: Surface, x: f64, y: f64, w: f64, h: f64) {
    let [u, v, a, b] = rect;
    let n = if m.distant { 4. } else { 12. };
    for i in js::range(0., n) {
        let l = x + w * (0.5 - i / n);
        let r = l - w / n;
        let t = y + h / 2.;
        let q = y - h / 2.;
        m.card(mat, [u + a * i / n, v, a / n, b], skin(l, t), skin(r, t), skin(r, q), skin(l, q));
    }
}

fn lamps<R: Fn(f64, f64) -> V>(m: &CoachMesh, skin: &impl Fn(f64) -> R, rear: bool) {
    let n = if m.detailed { 22. } else { 12. };
    for s in SIDES {
        // The red marker is higher and further outboard than the headlamp.
        for tail in [false, true] {
            let x = s * (if tail { 1.04 } else { 0.922 });
            let y = if tail { 1.873 } else { 1.676 };
            let r = if tail { 0.081 } else { 0.108 };
            let on = rear == tail;
            let c = if tail { rgb(0xff2116) } else { rgb(0xffe8b3) };
            let p = |d: f64| skin(d)(x, y);
            m.rod(RUBBER, rgb(0x1b1c22), p(-0.038), p(0.027), r * 1.53, n, r * 1.29, true);
            m.rod(TRIM, rgb(0x434451), p(0.025), p(0.039), r * 1.28, n, r * 1.09, true);
            m.rod(CHROME, rgb(0xdcdad0), p(0.038), p(0.054), r * 1.07, n, r, true);
            m.rod(RUBBER, SEAL, p(0.055), p(0.059), r * 0.88, n, r * 0.88, true);
            m.rod(
                if on { LED } else { GEL },
                if on {
                    c
                } else if tail {
                    rgb(0x75111a)
                } else {
                    rgb(0x939d9f)
                },
                p(0.06),
                p(0.071),
                r * 0.81,
                n,
                r * 0.72,
                true,
            );
            if on {
                m.sticker(
                    PANE,
                    [if tail { 4. } else { 2. }, 0., 1., 1.],
                    &flat_at(p(0.094)[2]),
                    x,
                    y,
                    if tail { 0.41 } else { 0.59 },
                    if tail { 0.41 } else { 0.59 },
                );
            }
            if m.detailed {
                for d in [-1., 0., 1.] {
                    let yy = y + d * r * 0.255;
                    m.rod(CHROME, rgb(0xe2ded9), [x - r * 0.575, yy, p(0.072)[2]], [x + r * 0.575, yy, p(0.072)[2]], 0.0027, 5., 0.0027, true);
                }
                for d in SIDES {
                    let q = x + d * r * 1.17;
                    m.rod(CHROME, rgb(0xaaa598), skin(0.032)(q, y), skin(0.046)(q, y), 0.007, 6., 0.007, true);
                }
            }
        }
    }
}

fn wiper<R: Fn(f64, f64) -> V>(m: &CoachMesh, skin: &impl Fn(f64) -> R) {
    // Single transverse wiper on the wide opening, parked towards the
    // smaller emergency-door light. The driver's eye is behind negative X.
    let anchor = skin(0.078);
    let glass = skin(0.049);
    m.wiper(anchor(-0.153, 1.882), [glass(-0.048, 1.977), glass(0.487, 2.512)], || {
        m.rod(RUBBER, SEAL, skin(0.008)(-0.153, 1.882), anchor(-0.153, 1.882), 0.043, 12., 0.043, true);
        m.rod(CHROME, rgb(0x787877), anchor(-0.153, 1.882), skin(0.086)(-0.153, 1.882), 0.018, 9., 0.018, true);
        m.tube(TRIM, rgb(0x1b1c22), &[anchor(-0.153, 1.882), anchor(-0.09, 1.946), anchor(0.19, 2.207)], 0.014, 7., false);
        m.rod(TRIM, rgb(0x394041), anchor(-0.093, 1.871), anchor(0.194, 2.187), 0.006, 6., 0.006, true);
        m.rod(TRIM, SEAL, anchor(0.19, 2.207), glass(0.19, 2.207), 0.021, 7., 0.021, true);
        m.tube(RUBBER, rgb(0x10141a), &[glass(-0.048, 1.977), glass(0.19, 2.207), glass(0.487, 2.512)], 0.011, 7., false);
        m.rod(TRIM, rgb(0x393b3d), skin(0.064)(0.004, 2.045), skin(0.064)(0.384, 2.422), 0.007, 5., 0.007, true);
    });
}

fn apron<R: Fn(f64, f64) -> V>(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, skin: &impl Fn(f64) -> R) {
    let end = -f.length / 2.;
    let base = f.floor - 0.225;
    let bottom = 0.239;
    let h = g.half;
    let taper = |y: f64| clamp((base - y) / (base - bottom), 0., 1.);
    let shell = |x: f64, y: f64| {
        let t = taper(y);
        let p = skin(0.)(x / (1. - 0.072 * t), y);
        [x, y, p[2] + 0.019 * t + 0.075 * t * t]
    };
    // Recess with rounded shoulders and a recessed back wall. The
    // upper edge continues through the lower edge of the main moulding.
    let aperture = |y: f64| 0.453 - 0.137 * (1. - js::sqrt(1. - js::pow(clamp((0.59 - y) / 0.137, 0., 1.), 2.)));
    let rim = |s: f64, y: f64| shell(s * aperture(y), y);
    let cavity = |p: V| [p[0], p[1], end + 0.404];
    for s in SIDES {
        m.patch(
            SILVER,
            rgb(0xbebfc0),
            &(|u: f64, v: f64| {
                let y = mix(0.453, base, v);
                shell(s * mix(aperture(y), h * (1. - 0.072 * taper(y)), u), y)
            }),
            if m.distant { 9. } else { 21. },
            12.,
        );
        m.patch(
            SILVER,
            rgb(0xbebfc0),
            &(|u: f64, v: f64| {
                let y = mix(bottom, 0.453, v);
                shell(s * u * h * (1. - 0.072 * taper(y)), y)
            }),
            if m.distant { 9. } else { 21. },
            3.,
        );
        m.patch(
            SILVER,
            rgb(0xadb1b3),
            &(|u: f64, v: f64| {
                let y = mix(bottom, base, v);
                let p = shell(s * h * (1. - 0.072 * taper(y)), y);
                [p[0], y, mix(p[2], g.front + 0.36, u)]
            }),
            2.,
            5.,
        );
        m.patch(
            TRIM,
            rgb(0x34353a),
            &(|u: f64, v: f64| {
                let p = rim(s, mix(0.453, base, v));
                [p[0], p[1], mix(p[2], end + 0.405, u)]
            }),
            1.,
            12.,
        );
        let x = s * 0.931;
        let outer = |d: f64| {
            move |x: f64, y: f64| {
                let p = shell(x, y);
                [x, y, p[2] - d]
            }
        };
        m.round(RUBBER, SEAL, &outer(0.012), x, 0.799, 0.187, 0.237, 0.068, 5.);
        m.ring(TRIM, rgb(0x9a9a94), &outer(0.016), x, 0.799, 0.197, 0.247, 0.068, 0.012);
        m.rod(TRIM, rgb(0x525358), outer(0.017)(x, 0.807), outer(0.074)(x, 0.807), 0.063, 9., 0.063, true);
        m.rod(CHROME, rgb(0x939698), outer(0.074)(x, 0.807), outer(0.086)(x, 0.807), 0.048, 7., 0.048, true);
        m.rod(TRIM, rgb(0x414244), outer(0.003)(s * 0.67, 0.768), outer(0.09)(s * 0.67, 0.768), 0.076, 9., 0.076, true);
    }
    let p = rim(1., 0.453);
    let q = rim(-1., 0.453);
    m.quad(TRIM, rgb(0x363a3e), p, q, cavity(q), cavity(p), None, None, None);
    m.box_(RUBBER, rgb(0x0a0c0f), [0., 0.738, end + 0.419], [0.94, 0.606, 0.037]);
    m.box_(TRIM, rgb(0x343433), [0., 0.69, end + 0.196], [0.526, 0.238, 0.42]);
    m.housing(TRIM, rgb(0x787977), [0., 0.84, end + 0.071], [0.425, 0.312, 0.244], 0.035, 'z', 4.);
    m.ring(CHROME, rgb(0xbcbcb8), &flat_at(end - 0.066), 0., 0.84, 0.406, 0.304, 0.03, 0.032);
    m.round(RUBBER, rgb(0x1a1b1b), &flat_at(end - 0.06), 0., 0.84, 0.348, 0.253, 0.02, 5.);
    m.rod(TRIM, rgb(0x737270), [0.086, 0.84, end - 0.06], [0.042, 0.84, end - 0.18], 0.079, 8., 0.044, true);
    m.box_(TRIM, rgb(0x8b8a81), [-0.085, 0.85, end - 0.086], [0.064, 0.118, 0.055]);
    if m.distant {
        return;
    }
    m.rod(RUBBER, SEAL, [0.042, 0.84, end - 0.18], [0.042, 0.84, end - 0.182], 0.027, 8., 0.027, true);
    m.rod(TRIM, rgb(0x949395), [-0.12, 0.85, end - 0.11], [-0.035, 0.85, end - 0.11], 0.021, 7., 0.021, true);
    m.rod(TRIM, rgb(0x696968), [-0.2, 0.932, end - 0.088], [-0.2, 0.755, end - 0.088], 0.014, 7., 0.014, true);
    m.rod(TRIM, rgb(0xb6b5ac), [0., 0.687, end - 0.015], [0., 0.687, end - 0.081], 0.04, 10., 0.04, true);
    m.rod(RUBBER, SEAL, [0., 0.687, end - 0.081], [0., 0.687, end - 0.083], 0.021, 9., 0.021, true);
    for y in [0.708, 0.972] {
        for s in SIDES {
            m.rod(CHROME, rgb(0x999897), [s * 0.117, y, end - 0.065], [s * 0.117, y, end - 0.086], 0.014, 6., 0.014, true);
        }
    }
    // Left-hand jumper cable and the heavier hose attached below the coupling.
    let lead = |x: f64, y: f64| [x, y, shell(x, y)[2] - 0.092];
    m.tube(
        RUBBER,
        rgb(0x111316),
        &[
            lead(0.93, 0.8),
            lead(0.96, 0.46),
            lead(0.93, 0.39),
            lead(0.86, 0.36),
            lead(0.638, 0.36),
            lead(0.57, 0.409),
            lead(0.568, 0.48),
            lead(0.67, 0.774),
        ],
        0.017,
        8.,
        false,
    );
    m.tube(
        RUBBER,
        rgb(0x18191b),
        &[
            lead(-0.67, 0.77),
            lead(-0.62, 0.53),
            lead(-0.539, 0.394),
            lead(-0.401, 0.34),
            lead(-0.243, 0.355),
            lead(-0.118, 0.414),
            [0., 0.567, end + 0.032],
        ],
        0.032,
        9.,
        false,
    );
    m.box_(TRIM, rgb(0x57595c), lead(0.783, 0.365), [0.041, 0.071, 0.046]);
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let h = g.half;
    let base = f.floor - 0.225;
    let end = -f.length / 2.;
    let cap = |x: f64| g.eave + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
    let skin = |depth: f64| {
        move |x: f64, y: f64| {
            let u = js::min(1., js::abs(x) / h);
            let corner = clamp((u - 0.676) / 0.324, 0., 1.);
            let sweep = 0.092 * u * u + 0.222 * (1. - js::sqrt(1. - corner * corner));
            let rake = (0.195 * js::pow(js::max(0., y - 1.59) / 2.16, 2.) + 0.099 * js::pow(clamp((y - 3.21) / 0.54, 0., 1.), 3.))
                * (1. - 0.85 * js::pow(u, 7.));
            [x, y, end + 0.132 + sweep + rake - depth]
        }
    };
    let nx = if m.distant {
        10.
    } else if m.detailed {
        24.
    } else {
        18.
    };
    let nv = if m.distant {
        6.
    } else if m.detailed {
        12.
    } else {
        8.
    };
    let low = 1.98;
    let top = 2.948;
    let span = |v: f64| 0.79 + 0.382 * js::sqrt(1. - js::pow(1. - v, 3.)) - 0.026 * js::pow(clamp((v - 0.94) / 0.06, 0., 1.), 2.);
    let point = |x: f64, y: f64| skin(0.)(x, y);
    let shoulder = |x: f64| base + 0.134 * js::sqrt(1. - js::pow(clamp((js::abs(x) - 0.364) / 0.146, 0., 1.), 2.));
    m.patch(
        SILVER,
        f.body,
        &(|u: f64, v: f64| {
            let x = h * (2. * u - 1.);
            point(x, mix(shoulder(x), low, v))
        }),
        nx * 2.,
        4.,
    );
    m.patch(
        TRIM,
        rgb(0x484b50),
        &(|u: f64, v: f64| {
            let x = 0.51 * (2. * u - 1.);
            let y = shoulder(x);
            [x, y, mix(point(x, y)[2], end + 0.409, v)]
        }),
        24.,
        1.,
    );
    m.patch(
        SILVER,
        f.body,
        &(|u: f64, v: f64| {
            let x = h * js::sin((u - 0.5) * js::PI);
            point(x, mix(top, cap(x), v))
        }),
        nx * 2.,
        5.,
    );
    m.patch(
        SILVER,
        f.body,
        &(|u: f64, v: f64| {
            let x = h * js::sin((u - 0.5) * js::PI);
            let y = cap(x);
            [x, y, mix(point(x, y)[2], g.front, v)]
        }),
        if m.detailed { 32. } else { 14. },
        2.,
    );
    for s in SIDES {
        m.patch(SILVER, f.body, &(|u: f64, v: f64| point(s * mix(span(v), h, u), mix(low, top, v))), nx, nv);
        m.patch(
            SILVER,
            f.body,
            &(|u: f64, v: f64| {
                let y = mix(base, g.eave, v);
                [s * h, y, mix(point(s * h, y)[2], g.front, u)]
            }),
            1.,
            7.,
        );
        // Short paired aerials immediately behind the roof roll.
        let x = s * 1.26;
        let y = cap(x);
        let z = g.front + 0.152;
        m.box_(TRIM, rgb(0x545761), [x, y, z], [0.126, 0.043, 0.247]);
        m.rod(RUBBER, rgb(0x31363c), [x, y, z], [x, y + 0.125, z + 0.008], 0.046, 8., 0.023, true);
    }
    // Nested U-shaped paint boundaries continue around the silver
    // cheeks. No opaque sheet crosses either window aperture.
    for [y0, width, color, depth, exponent] in
        [[1.164, 1.314, RED, 0.009, 0.302], [1.439, 1.314, BLUE, 0.015, 0.458], [1.60, 1.194, MASK, 0.021, 0.50]]
    {
        let face = skin(depth);
        let radius = |y: f64| width * js::pow(1. - js::pow(1. - clamp((y - y0) / (2.49 - y0), 0., 1.), 2.7), exponent);
        m.patch(
            PAINT,
            color,
            &(|u: f64, v: f64| {
                let y = mix(y0, low, v * v);
                face((2. * u - 1.) * radius(y), y)
            }),
            nx,
            nv,
        );
        for s in SIDES {
            m.patch(
                PAINT,
                color,
                &(|u: f64, v: f64| {
                    let y = mix(low, top, v);
                    face(s * mix(span(v), radius(y), u), y)
                }),
                5.,
                nv,
            );
        }
        if color == RED {
            continue;
        }
        m.patch(
            PAINT,
            color,
            &(|u: f64, v: f64| {
                let x = width * (2. * u - 1.);
                face(x, mix(top, cap(x) - 0.002, v))
            }),
            nx,
            7.,
        );
    }
    let frame = skin(0.028);
    let glass = skin(0.017);
    let bar = 0.584;
    for narrow in [false, true] {
        let side = |u: f64, v: f64| {
            if narrow { mix(bar + 0.026, span(v) - 0.045, u) } else { mix(0.045 - span(v), bar - 0.026, u) }
        };
        m.patch(PANE, rgb(0x172937), &(|u: f64, v: f64| glass(side(u, v), mix(low, top, v))), if narrow { 7. } else { nx }, nv);
        for s in SIDES {
            let outer = (s > 0.) == narrow;
            m.patch(
                RUBBER,
                SEAL,
                &(|u: f64, v: f64| {
                    let x = side(if s < 0. { 0. } else { 1. }, v);
                    frame(x + s * u * (if outer { 0.048 } else { 0.027 }), mix(low, top, v))
                }),
                2.,
                nv,
            );
            // Recess the inside edge into the lining so a view from the
            // driver's seat cannot see daylight around the rubber seal.
            m.patch(
                RUBBER,
                SEAL,
                &(|u: f64, v: f64| {
                    let x = side(if s < 0. { 0. } else { 1. }, v);
                    skin(mix(0.028, -0.046, u))(x, mix(low, top, v))
                }),
                1.,
                nv,
            );
            if outer && m.detailed {
                // Black inner finish over the exposed edge of the painted nose.
                m.patch(
                    RUBBER,
                    rgb(0x272d33),
                    &(|u: f64, v: f64| {
                        let x = side(if s < 0. { 0. } else { 1. }, v) + s * u * 0.081;
                        skin(-0.046 + 0.038 * u)(x, mix(low, top, v))
                    }),
                    2.,
                    nv,
                );
            }
            m.patch(
                RUBBER,
                SEAL,
                &(|u: f64, v: f64| {
                    let t = if s > 0. { 1. - v * 0.044 } else { v * 0.044 };
                    frame(side(u, t), mix(low, top, t))
                }),
                nx,
                4.,
            );
            m.patch(
                RUBBER,
                SEAL,
                &(|u: f64, v: f64| skin(mix(0.028, -0.046, v))(side(u, if s > 0. { 1. } else { 0. }), if s > 0. { top } else { low })),
                nx,
                1.,
            );
        }
    }
    // Structural joint around the emergency door, left when viewed head-on.
    let seam = skin(0.034);
    for x in [bar, 1.287] {
        m.patch(RUBBER, SEAL, &(|u: f64, v: f64| seam(x + u * 0.011, mix(1.119, top, v))), 1., 10.);
    }
    for y in [1.119, top] {
        m.patch(RUBBER, SEAL, &(|u: f64, v: f64| seam(mix(bar, 1.298, u), y + 0.009 * v)), 12., 1.);
    }
    if m.detailed {
        for x in [bar + 0.048, 1.186] {
            for y in js::upto(2.02, top, 0.199) {
                m.rod(CHROME, rgb(0x9b9d9a), seam(x, y), skin(0.039)(x, y), 0.005, 6., 0.005, true);
            }
        }
    }
    let visor = |width: f64, base: f64, height: f64, d: f64, color: f64| {
        let sign = skin(d);
        m.patch(
            PAINT,
            color,
            &(|u: f64, v: f64| {
                let x = mix(-1., 1., u);
                sign(width * x, base + v * height * (0.365 + 0.635 * js::sqrt(1. - js::pow(x, 6.))))
            }),
            nx * 2.,
            5.,
        );
    };
    visor(0.836, 2.937, 0.453, 0.029, rgb(0x0e1116));
    visor(0.815, 2.956, 0.412, 0.038, rgb(0x39414b));
    visor(0.767, 2.987, 0.344, 0.047, rgb(0x0b1116));
    plate(m, INK, PLACARD.service, &skin(0.059), 0.451, 3.122, 0.38, 0.198);
    plate(m, INK, PLACARD.destination, &skin(0.059), -0.218, 3.122, 0.909, 0.205);
    plate(m, GLYPH, PLACARD.emblem, &skin(0.037), 0., 1.441, 0.831, 0.222);
    let number = if rear { PLACARD.tail_number } else { PLACARD.number };
    plate(m, DARK_GLYPH, number, &skin(0.036), 0., 1.248, if rear { 0.878 } else { 0.667 }, 0.161);
    if !m.distant {
        let z = (f.doors[0] + f.doors[1]) / 2. + 0.81;
        for s in SIDES {
            m.sticker(DARK_GLYPH, number, &side_at(s * (h + 0.016)), z, f.floor + 0.259, -s * (if rear { 0.54 } else { 0.408 }), 0.117);
        }
    }
    lamps(m, &skin, rear);
    wiper(m, &skin);
    apron(m, f, g, &skin);
}
