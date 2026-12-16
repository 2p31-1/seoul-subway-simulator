//! East platform, after LERK's 2018-09-16 Hanyang platform photograph
//! (Commons: Seoul-metro-209-Hanyang-university-station-platform-20180916-095226.jpg).
use super::super::{REFLECT, block, inscription_at_scale};
use super::{Mesh, Route, Stop};
use glam::Vec3;

pub(super) fn furnishings(m: &mut Mesh, route: &Route, stop: &Stop) {
    // Sample each rigid item separately. South is also reading-right when
    // facing this wall, regardless of which running rail supplies the frame.
    let dir = route.dir as f32;
    let wall = (if route.dir == 1 { -3.86 } else { 0. }) - dir * 5.95;
    let sample = |d| route.sample(stop.d + d * dir);
    for d in [-104., -64., -24., 16., 56., 96.] {
        let f = sample(d + 0.03);
        let at = |inset, h, south| f.at(wall + dir * inset, 1.13 + h, dir * south);
        nameplate(m, at, f.f * dir, f.up);

        for center in [d - 0.12, d + 1.75] {
            let f = sample(center);
            let inset = 0.51;
            let mut part = |x, h: f32, south, size, color| {
                block(
                    m,
                    f,
                    [wall + dir * (inset + x), 1.13 + h, dir * south],
                    size,
                    color,
                );
            };
            // A slim enamel slab over a recessed pan. The end frames are
            // open above the seat, with the polished edge bent over each leg.
            let at = |x, h, z| f.at(wall + dir * (inset + x), 1.13 + h, dir * z);
            part(0., 0.251, 0., [0.55, 0.078, 1.48], 0x373038);
            part(0., 0.307, 0., [0.58, 0.034, 1.48], REFLECT | 0xe1dded);
            for z in [-0.74, 0.74] {
                part(0., 0.034, z, [0.6, 0.021, 0.032], 0x504958);
                for x in [-0.3, 0.3] {
                    part(x, 0.025, z, [0.034, 0.04, 0.032], 0x292832);
                    part(x, 0.16, z, [0.027, 0.27, 0.065], 0x453c45);
                }
            }
            // Cool ceiling wash across the slightly crowned enamel face.
            let profile = [
                (-0.29, 0.324, 0x6b758e),
                (-0.22, 0.329, 0x9eaec9),
                (0.27, 0.329, 0xddeaff),
                (0.29, 0.324, 0xeffaff),
            ];
            for pair in profile.windows(2) {
                let (x, y, a) = pair[0];
                let (u, v, b) = pair[1];
                m.tinted_quad(
                    [
                        at(x, y, -0.74),
                        at(u, v, -0.74),
                        at(u, v, 0.74),
                        at(x, y, 0.74),
                    ],
                    [a, b, b, a].map(|c| (78 << 24) | c),
                );
                for z in [-0.74, 0.74] {
                    m.quad(
                        at(x, 0.324, z),
                        at(u, 0.324, z),
                        at(u, v, z),
                        at(x, y, z),
                        REFLECT | 0xe1dded,
                    );
                }
            }
            for z in [-0.74, 0.74] {
                for side in [-1., 1.] {
                    armrest(m, |x, h, t| at(side * x, h, z + t));
                }
            }
        }

        let f = sample(d + 5.31);
        // Recess the mounting box behind the overhanging silver fascia.
        let stand_off = 0.041;
        let mid = 1.13 + 1.79;
        block(
            m,
            f,
            [wall + dir * stand_off * 0.5, mid, 0.],
            [stand_off, 1.68, 4.06],
            0x797479,
        );
        let at = |inset, h: f32, south: f32| {
            f.at(
                wall + dir * (stand_off + inset),
                mid + (h - 1.64) * 1.40,
                dir * south * 1.22,
            )
        };
        block(
            m,
            f,
            [wall + dir * (stand_off + 0.03), mid, 0.],
            [0.06, 1.83, 4.12],
            REFLECT | 0x898994,
        );
        maps(m, at);
    }
}

// Sweep half a steel strap from the leg through a quarter turn to the midpoint.
fn armrest(m: &mut Mesh, at: impl Fn(f32, f32, f32) -> Vec3) {
    let section = |x, h, dx, dy| {
        let point = |s, t| at(x + dx * s, h + dy * s, t);
        [
            point(-1., -0.035),
            point(1., -0.035),
            point(1., 0.035),
            point(-1., 0.035),
        ]
    };
    let mut prev = section(0.3, 0.295, 0.012, 0.);
    let mut connect = |next: [Vec3; 4]| {
        let edge = [0x595760; 4];
        let face = [0x696a74, 0xdedfe6, 0xdedfe6, 0x696a74];
        for (j, colors) in [edge, face, edge, face].into_iter().enumerate() {
            let k = (j + 1) % 4;
            m.tinted_quad(
                [prev[j], prev[k], next[k], next[j]],
                colors.map(|c| REFLECT | c),
            );
        }
        prev = next;
    };
    for i in 0..=4 {
        let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_8).sin_cos();
        connect(section(
            0.259 + 0.041 * cos,
            0.539 + 0.041 * sin,
            0.012 * cos,
            0.012 * sin,
        ));
    }
    connect(section(0., 0.58, 0., 0.012));
}

const ENAMEL: u32 = 74 << 24;
const DIFFUSER: u32 = 75 << 24;
const GREEN: u32 = ENAMEL | 0x00864b;
const WHITE: u32 = DIFFUSER | 0x839ab6;
const INK: u32 = 0x182031;

fn nameplate(m: &mut Mesh, at: impl Fn(f32, f32, f32) -> Vec3, right: Vec3, up: Vec3) {
    let p = |depth, x, y| at(depth, 1.65 + y, x);
    // Sweep the enamel lip around both ends and across the straight runs.
    // The inner return shades the perimeter of the recessed lightbox.
    let profile = [
        (0., 0.284, ENAMEL | 0x153621),
        (0.074, 0.296, ENAMEL | 0x005936),
        (0.088, 0.296, GREEN),
        (0.092, 0.293, GREEN),
        (0.092, 0.239, GREEN),
        (0.09, 0.235, ENAMEL | 0x006147),
        (0.078, 0.235, ENAMEL | 0x00342e),
    ];
    let span = 0.635;
    let section = |i: usize| {
        let side = if i < 17 { 1. } else { -1. };
        let (sin, cos) = ((i % 17) as f32 * std::f32::consts::PI / 16.).sin_cos();
        let top = -side * cos > 0.5;
        profile.map(|(d, r, color)| {
            let point = p(d, side * (span + 0.79 * r * sin), -side * r * cos);
            // The top lip catches the overhead strip directly.
            let tint = if top && color == GREEN {
                ENAMEL | 0x00cd89
            } else {
                color
            };
            (point, tint)
        })
    };
    let mut prev = section(33);
    for i in 0..34 {
        let next = section(i);
        for j in 1..profile.len() {
            let corners = [prev[j - 1], next[j - 1], next[j], prev[j]];
            m.tinted_quad(corners.map(|v| v.0), corners.map(|v| v.1));
        }
        prev = next;
    }
    let mut capsule = |depth, x, half_span, rx, ry, left, right| {
        let edge = |i: i32| {
            let a = (i as f32 - 8.) * std::f32::consts::PI / 16.;
            let w = half_span + rx * a.cos();
            (x - w, x + w, ry * a.sin())
        };
        for i in 0..16 {
            let (l, r, y) = edge(i);
            let (a, b, v) = edge(i + 1);
            m.tinted_quad(
                [
                    p(depth, l, y),
                    p(depth, r, y),
                    p(depth, b, v),
                    p(depth, a, v),
                ],
                [left, right, right, left],
            );
        }
    };
    capsule(
        0.078,
        0.,
        span,
        0.186,
        0.235,
        DIFFUSER | 0x82b0db,
        DIFFUSER | 0xb1dfff,
    );
    let badge = ENAMEL | 0x007c3e;
    capsule(0.082, -0.66, 0., 0.137, 0.19, badge, badge);
    capsule(0.036, 1.11, 0., 0.074, 0.089, WHITE, WHITE);
    // Shadow of the top return on the diffuser, fading around both bends.
    m.tinted_quad(
        [
            p(0.079, -span, 0.205),
            p(0.079, span, 0.205),
            p(0.079, span, 0.235),
            p(0.079, -span, 0.235),
        ],
        [0x82b0db, 0xb1dfff, 0x35465a, 0x35465a].map(|c| DIFFUSER | c),
    );
    for (side, tint) in [(-1., 0x82b0db), (1., 0xb1dfff)] {
        let edge = |i: i32, r: f32| {
            let (s, c) = (i as f32 * std::f32::consts::PI / 16.).sin_cos();
            p(0.079, side * (span + r * 0.79 * s), r * c)
        };
        for i in 0..5 {
            let shade = if i == 4 { tint } else { 0x35465a };
            m.tinted_quad(
                [
                    edge(i, 0.205),
                    edge(i + 1, 0.205),
                    edge(i + 1, 0.235),
                    edge(i, 0.235),
                ],
                [tint, tint, shade, 0x35465a].map(|c| DIFFUSER | c),
            );
        }
    }
    // Narrow butt joint where the two enamel halves meet.
    for y in [-1., 1.] {
        m.quad(
            p(0.093, 0.435, y * 0.239),
            p(0.093, 0.441, y * 0.239),
            p(0.093, 0.441, y * 0.293),
            p(0.093, 0.435, y * 0.293),
            ENAMEL | 0x005338,
        );
    }
    for (a, b, color) in [(0.8, 1.80, GREEN), (1.80, 2.27, WHITE)] {
        m.quad(
            p(0.032, a, -0.114),
            p(0.032, b, -0.114),
            p(0.032, b, 0.114),
            p(0.032, a, 0.114),
            color,
        );
    }
    // Individual advances for the widely tracked, condensed station lettering.
    // Overlapping strikes give the light system face the weight of the vinyl print.
    for (text, x, y, w, stretch, color, weight) in [
        (
            "209",
            -0.662,
            -0.003,
            0.24,
            1.68,
            DIFFUSER | 0x7da7bc,
            0.012,
        ),
        ("한", -0.17, 0.05, 0.15, 1.45, 0x323342, 0.008),
        ("양", 0.058, 0.05, 0.138, 1.54, 0x323342, 0.008),
        ("대", 0.278, 0.05, 0.152, 1.36, 0x323342, 0.008),
        ("Hanyang Univ.", -0.09, -0.134, 0.477, 1.35, 0x555970, 0.004),
        ("漢陽大", 0.324, -0.12, 0.202, 1.26, 0x555970, 0.003),
    ] {
        let strikes: &[f32] = if weight > 0.01 {
            &[-0.5, 0., 0.5]
        } else {
            &[-0.5, 0.5]
        };
        for &offset in strikes {
            inscription_at_scale(
                m,
                text,
                p(0.086, x + offset * weight, y + offset * weight * 0.6),
                right,
                up * stretch,
                w,
                0.25,
                color,
                3.,
            );
        }
    }
    for (text, x, y, w, h, color) in [
        ("210", 1.11, 0., 0.145, 0.089, GREEN),
        ("뚝섬", 1.29, 0., 0.19, 0.106, WHITE),
        ("Ttukseom", 1.585, 0., 0.285, 0.079, WHITE),
        ("↗", 2.20, 0.017, 0.091, 0.091, 0x525969),
    ] {
        inscription_at_scale(m, text, p(0.04, x, y), right, up, w, h, color, 1.);
    }
    // Lift and toilets beside the diagonal direction arrow.
    for x in [1.889_f32, 2.048] {
        let mut rect = |z, y, w, h, color| {
            let c = p(if color == WHITE { 0.04 } else { 0.036 }, x + z, y);
            let a = right * w * 0.5;
            let b = up * h * 0.5;
            m.quad(c - a - b, c + a - b, c + a + b, c - a + b, color);
        };
        rect(0., 0., 0.132, 0.15, 0x414555);
        for z in [-0.028, 0.028] {
            rect(z, 0.036, 0.022, 0.022, WHITE);
            rect(z, -0.019, 0.032, 0.072, WHITE);
        }
        if x < 2. {
            for z in [-0.056, 0.056] {
                rect(z, 0., 0.007, 0.13, WHITE);
            }
        }
    }
}

fn maps(m: &mut Mesh, at: impl Fn(f32, f32, f32) -> Vec3) {
    const GLAZED: u32 = 76 << 24;
    let rails = [-1.68, -0.66, 0.19, 0.55, 1.32, 1.68];
    // Mitred rails stand proud of the printing. Each pane has a dark
    // gasket, a bright bevel and a narrow seam against the next frame.
    let mut frame = |l, r, bottom, top| {
        let ring = |depth, inset: f32| {
            [
                at(depth, bottom + inset, l + inset),
                at(depth, bottom + inset, r - inset),
                at(depth, top - inset, r - inset),
                at(depth, top - inset, l + inset),
            ]
        };
        let profile = [
            (0.06, 0., 0x393944),
            (0.096, 0.004, 0x888796),
            (0.098, 0.012, 0xf5f6ff),
            (0.091, 0.019, 0xbabdc8),
            (0.065, 0.019, 0x393944),
            (0.065, 0.026, 0x525665),
        ];
        for pair in profile.windows(2) {
            let (d, x, a) = pair[0];
            let (e, y, b) = pair[1];
            let outer = ring(d, x);
            let inner = ring(e, y);
            for i in 0..4 {
                let j = (i + 1) % 4;
                m.tinted_quad(
                    [outer[i], outer[j], inner[j], inner[i]],
                    [a, a, b, b].map(|c| REFLECT | c),
                );
            }
        }
    };
    frame(-1.68, 1.68, 2.02, 2.29);
    for pair in rails.windows(2) {
        frame(pair[0], pair[1], 0.99, 2.02);
    }

    let mut pane = |depth, l, r, bottom, top, low, high| {
        m.tinted_quad(
            [
                at(depth, bottom, l),
                at(depth, bottom, r),
                at(depth, top, r),
                at(depth, top, l),
            ],
            [low, low, high, high].map(|c| GLAZED | c),
        );
    };
    pane(0.064, -1.66, 1.66, 2.04, 2.27, 0x525969, 0xbab9ad);
    for pair in rails.windows(2) {
        let (l, r) = (pair[0] + 0.02, pair[1] - 0.02);
        pane(0.064, l, r, 1.01, 1.69, 0x9fa9b9, 0xd6d6cd);
        pane(0.064, l, r, 1.69, 2., 0xe8efff, 0xa0aabc);
    }
    pane(0.068, -1.649, -1.06, 1.13, 1.72, 0xffed08, 0xffff42);

    let mut band = |depth, l, r, y, rise, h, color| {
        m.quad(
            at(depth, y, l),
            at(depth, y + rise, r),
            at(depth, y + rise + h, r),
            at(depth, y + h, l),
            REFLECT | color,
        );
    };
    band(0.068, 0.42, 1.63, 2.06, 0.072, 0.034, 0xf5f6ff);

    // Yellow wayfinding panel, with lift and stair symbols above the index.
    for x in [-1.57, -1.33] {
        band(0.071, x, x + 0.18, 1.435, 0., 0.17, 0x96872c);
    }
    for i in 0..3 {
        let d = i as f32 * 0.04;
        band(0.074, -1.54 + d, -1.51 + d, 1.47, 0., 0.094, 0xffffff);
        band(0.074, -1.30 + d, -1.26 + d, 1.46 + d, 0., 0.033, 0xffffff);
        band(0.071, -1.57, -1.21 + d, 1.28 + d, 0., 0.017, 0x665f39);
    }
    let routes = [0x305895, 0x169455, 0xe4833e, 0x399ac7, 0x88579b];
    for (i, color) in routes.into_iter().enumerate() {
        let y = 1.59 - i as f32 * 0.114;
        for x in [-1., 0.24, 1.36] {
            band(0.068, x, x + 0.066, y, 0., 0.057, color);
            band(0.068, x + 0.085, x + 0.211, y + 0.016, 0., 0.023, 0x525d70);
        }
    }

    // Local line strip, with a red locator at Hanyang and station ticks.
    band(0.068, -0.61, 0.11, 1.27, 0.255, 0.082, routes[1]);
    for i in 0..6 {
        let x = -0.56 + i as f32 * 0.12;
        let y = 1.31 + (x + 0.61) * 0.354;
        band(0.071, x - 0.023, x + 0.023, y - 0.022, 0., 0.044, 0xffffff);
        band(0.071, x, x + 0.07, y + 0.07, 0.04, 0.018, INK);
    }
    band(0.074, -0.475, -0.405, 1.237, 0., 0.135, 0xc63745);

    // Wider network sheet: Line 2 loop, crossing routes and interchanges.
    for (l, r, y, rise, h, line) in [
        (0.59, 0.84, 1.57, -0.24, 0.027, 0),
        (0.84, 1.25, 1.33, 0., 0.027, 0),
        (0.59, 0.96, 1.14, 0.37, 0.026, 2),
        (0.96, 1.25, 1.51, 0., 0.026, 2),
        (0.65, 1.19, 1.65, -0.55, 0.03, 3),
        (0.59, 1.25, 1.38, 0.05, 0.021, 4),
        (0.74, 1.12, 1.22, 0., 0.032, 1),
        (0.74, 1.12, 1.51, 0., 0.032, 1),
        (0.74, 0.78, 1.252, 0., 0.258, 1),
        (1.08, 1.12, 1.252, 0., 0.258, 1),
    ] {
        band(0.068 + line as f32 * 0.002, l, r, y, rise, h, routes[line]);
    }
    for (x, y) in [(0.76, 1.41), (0.96, 1.52), (1.1, 1.34), (1.05, 1.24)] {
        band(0.079, x - 0.029, x + 0.029, y - 0.024, 0., 0.048, 0xffffff);
    }
}
