//! src/train/photo/K9.ts
#![allow(non_snake_case)]
use crate::js;
use crate::operators::{Operator, Slot, paint};
use crate::train::util::*;
// Original 9000 series, set 917. Dimensions below are estimates from the
// earlier Gaehwa cars, including the open escape hatch of 9001.
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_Line_9_9000_series_9515_at_Gaehwa_Station.JPG
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_Line_9_9000_series_9520_at_Gaehwa_Station.JPG
// https://commons.wikimedia.org/wiki/File:SeoulMetro9_Train_9502.JPG
// https://commons.wikimedia.org/wiki/File:Metro9_subway_front.JPG
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;

const BLACK: f64 = rgb(0x11151a);
const SILVER: f64 = rgb(0xc4c8cc);
const GOLD: f64 = rgb(0xba904d);

pub const SATIN: Finish = Finish::new([0.29, 0.35, 0.064, 2.]);

pub const LACQUER: Finish = Finish::new([0.28, 0.27, 0.052, 1.]);

const CARBON: Finish = Finish::new([0.24, 0.12, 0.032, 1.]);

// The band stops at the door jamb. Its alternating bars travel with each
// leaf, including the recessed strip at the centre seal.
pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let S = side_at(x + js::sign(x) * 0.004);
    let y = f.floor + 0.282;
    let step = 0.077;
    let door = js::abs(x) < f.width / 2. - 0.018;
    if !door {
        m.sheet(LACQUER, GOLD, &S, z0, y, z1, y + 5. * step, None);
        return;
    }
    let center = f.doors.iter().copied().find(|&z| js::abs((z0 + z1) * 0.5 - z) < f.door_width / 2.);
    if center.is_none() {
        return;
    }
    let d = if (z0 + z1) / 2. > center.unwrap() { 1. } else { -1. };
    let a = if d > 0. { z0 } else { z1 };
    let b = if d > 0. { z1 } else { z0 };
    for i in js::range(0., 5.) {
        m.sheet(LACQUER, GOLD, &S, a, y + i * step, if js::truthy(i % 2.) { b - 0.122 * d } else { b }, y + (i + 1.) * step, None);
    }
}

// type Face=(depth?:number)=>Surface

fn badge<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, y: f64) {
    paint(m, Operator::Nine, Slot::SymbolOnDark, &S(0.024), 0., y, -0.302, 0.302);
}

fn lamps<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, rear: bool, d: f64) {
    let x = d * 1.025;
    let y = 3.245;
    m.round(TRIM, rgb(0x333a40), &S(0.015), x, y, 0.263, 0.208, 0.029, 5.);
    m.ring(CHROME, rgb(0xa9a9ab), &S(0.021), x, y, 0.205, 0.154, 0.023, 0.012);
    m.round(TRIM, rgb(0x232b34), &S(0.022), x, y, 0.181, 0.13, 0.016, 5.);
    let p = |z: f64| S(z)(x, y);
    // The whole square reflector shines: https://2427junction.com/61a-6951kr.jpg
    m.round(if rear { CHROME } else { LED }, if rear { rgb(0x667480) } else { rgb(0xffe8bd) }, &S(0.03), x, y, 0.172, 0.121, 0.03, 5.);
    m.rod(CHROME, rgb(0xb9b6aa), p(0.031), p(0.036), 0.03, 12., 0.03, true);
    if !rear {
        m.sticker(PANE, [2., 0., 1., 1.], &S(0.065), x, y, 0.55, 0.55);
    }
    let cx = 0.94 * d;
    let cy = 1.596;
    m.round(RUBBER, rgb(0x07080c), &S(0.015), cx, cy, 0.313, 0.118, 0.009, 5.);
    m.round(CARBON, rgb(0x77101b), &S(0.024), cx, cy, 0.282, 0.087, 0.011, 5.);
    if m.distant {
        if rear {
            m.sheet(LED, rgb(0xff1910), &S(0.03), cx - 0.115, cy - 0.03, cx + 0.115, cy + 0.03, None);
        }
        return;
    }
    for i in js::range_to(-7., 7.) {
        for row in js::range_to(-1., 1.) {
            let x = cx + i * 0.016;
            let y = cy + row * 0.019;
            m.sheet(
                if rear { LED } else { TRIM },
                if rear { rgb(0xff240d) } else { rgb(0xa5232c) },
                &S(0.03),
                x - 0.006,
                y - 0.007,
                x + 0.006,
                y + 0.007,
                None,
            );
        }
    }
    if rear {
        m.sticker(PANE, [4., 0., 1., 1.], &S(0.039), cx, cy, 0.398, 0.253);
    }
}

fn apron(m: &CoachMesh, g: &CarSpace, z: f64) {
    let half = g.half;
    let front = g.front;
    let a = z + 0.018;
    // The pilot is a continuous folded surround with a tapered opening,
    // leaving sight lines to the coupler carrier and the lower socket.
    for d in SIDES {
        let profile = |x: f64, y: f64, depth: f64| [x * d, y, a + depth];
        let outer = [
            [d * (half - 0.169), 1.119, a + 0.095],
            [d * (half - 0.166), 0.974, a + 0.089],
            [d * (half - 0.169), 0.96, a + 0.101],
            [d * 1.19, 0.46, a + 0.154],
            [d * 1.15, 0.405, a + 0.16],
            [d * 1.14, 0.385, a + 0.162],
            [d * 1.085, 0.22, a + 0.154],
        ];
        let inner = [
            profile(0.472, 1.119, 0.011),
            profile(0.569, 0.974, 0.005),
            profile(0.57, 0.96, 0.018),
            profile(0.506, 0.46, 0.069),
            profile(0.478, 0.405, 0.077),
            profile(0.445, 0.385, 0.079),
            profile(0.445, 0.22, 0.069),
        ];
        let bevel = outer
            .iter()
            .copied()
            .enumerate()
            .map(|(i, [x, y, k])| {
                let i = i as f64;
                [x + d * (if i < 3. { 0.145 } else { 0.12 }), y, k + 0.083]
            })
            .collect::<Vec<_>>();
        let side = bevel
            .iter()
            .copied()
            .map(|[_, y, _]| [d * (half - 0.01 - 0.87 * js::max(0., 0.76 - y)), y, front + 0.045 + (1.119 - y) * 0.56])
            .collect::<Vec<_>>();
        m.loft(SATIN, rgb(0xc0c3c5), &inner, &outer, false);
        m.loft(SATIN, rgb(0xbcbec0), &outer, &bevel, false);
        let fold = bevel
            .iter()
            .copied()
            .enumerate()
            .map(|(i, [x, y, k])| {
                let i = i as f64;
                [mix(x, side[i as usize][0], 0.82), y, k + 0.013]
            })
            .collect::<Vec<_>>();
        m.loft(SATIN, rgb(0xbdc0c4), &bevel, &fold, false);
        m.loft(ALLOY, rgb(0xa4a6a7), &fold, &side, false);
        // Return the flange to the rounded cowl instead of leaving the outer
        // corners open above the pilot.
        m.quad(SATIN, SILVER, outer[0], bevel[0], [d * half, 1.119, front], profile(half - 0.169, 1.119, -0.04), None, None, None);
        m.quad(SATIN, SILVER, [d * half, 1.119, front], bevel[0], bevel[1], [d * half, 0.974, front], None, None, None);
        m.loft(TRIM, rgb(0x404349), &inner, &inner.iter().copied().map(|[x, y, _]| [x, y, front + 0.196]).collect::<Vec<_>>(), false);
        m.quad(SATIN, rgb(0xc0c3c5), inner[5], inner[6], profile(0., 0.22, 0.069), profile(0., 0.385, 0.079), None, None, None);
        let sill = |k: f64| profile(0.958, 0.964, k);
        m.tube(RUBBER, rgb(0x44474b), &[inner[1], sill(0.033), outer[1], bevel[1], side[1]], 0.005, 6., false);
        m.box_(TRIM, rgb(0x4b525b), [d * 0.479, 0.749, a + 0.254], [0.137, 0.196, 0.185]);
        m.box_(RUBBER, rgb(0x111719), [d * 0.479, 0.749, a + 0.157], [0.062, 0.127, 0.017]);
        // Gaehwa, 9512 and 9520: daylight below the coupler arms. The
        // stepped carrier is clearer on 9023 (Commons: 9호선 열차.JPG).
        // Mirror the visible arm; its section and inset are estimates.
        let section = |x: f64, y: f64| [[-d, -1.], [d, -1.], [d, 1.], [-d, 1.]].map(|[u, v]| profile(x, y + u * 0.033, 0.218 + v * 0.05));
        let arm = [section(0.118, 0.765), section(0.268, 0.765), section(0.392, 0.702), section(0.448, 0.702)];
        for pair in arm.windows(2) {
            m.loft(TRIM, rgb(0x82868a), &pair[0], &pair[1], true);
        }
        if !m.distant {
            m.rod(TRIM, rgb(0xa3a7ab), profile(0.236, 0.765, 0.179), profile(0.236, 0.765, 0.154), 0.019, 6., 0.019, true);
        }
    }
    // Keep the fixed head anchored to the underframe without blanking
    // the entire opening with a solid black panel.
    m.box_(TRIM, rgb(0x34383c), [0., 0.895, front + 0.167], [0.416, 0.6, 0.091]);
    m.box_(TRIM, rgb(0x242831), [0., 0.37, a + 0.26], [0.944, 0.032, 0.361]);
    // The head hangs inside the well, not before it.
    let a = a + 0.19;
    m.box_(TRIM, rgb(0x363a40), [0., 0.809, a + 0.141], [0.263, 0.177, 0.513]);
    m.housing(TRIM, rgb(0x484c50), [0., 0.827, a - 0.137], [0.334, 0.255, 0.157], 0.024, 'z', 4.);
    let plate = flat_at(a - 0.22);
    m.ring(ALLOY, rgb(0xa1a39e), &plate, 0., 0.827, 0.346, 0.267, 0.019, 0.025);
    m.round(RUBBER, BLACK, &plate, 0., 0.827, 0.295, 0.211, 0.011, 5.);
    m.rod(TRIM, rgb(0x8d8882), [0.06, 0.827, a - 0.221], [0.06, 0.818, a - 0.324], 0.084, 9., 0.04, true);
    m.rod(TRIM, rgb(0x393d3e), [0.06, 0.818, a - 0.324], [0.06, 0.818, a - 0.327], 0.021, 9., 0.021, true);
    m.box_(TRIM, rgb(0x646865), [-0.093, 0.824, a - 0.239], [0.085, 0.132, 0.046]);
    m.housing(TRIM, rgb(0x91969a), [0., 0.53, a - 0.087], [0.372, 0.179, 0.221], 0.019, 'z', 4.);
    for d in SIDES {
        let x = 0.085 * d;
        m.fill(PAINT, rgb(0xffcb23), &flat_at(a - 0.201), &[[x - 0.021, 0.506], [x + 0.021, 0.506], [x, 0.549]]);
        m.box_(TRIM, rgb(0x565b60), [d * 0.151, 0.678, a - 0.078], [0.049, 0.156, 0.165]);
        if !m.distant {
            for y in [0.468, 0.59, 0.721, 0.933] {
                m.rod(CHROME, rgb(0xa7a9a6), [d * 0.149, y, a - 0.196], [d * 0.149, y, a - 0.233], 0.012, 6., 0.012, true);
            }
        }
    }
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let front = g.front;
    let eave = g.eave;
    let half = g.half;
    let z = -f.length / 2. + 0.117;
    let roof = |x: f64| eave + (f.height - eave) * js::pow(js::max(0., 1. - js::pow(x / half, 2.)), 0.29);
    let S = |depth: f64| {
        move |x: f64, y: f64| {
            let r = js::abs(x) / half;
            let turn = 1. - js::sqrt(js::max(0., 1. - js::pow(clamp((r - 0.854) / 0.146, 0., 1.), 2.)));
            let offset = 0.038 * r * r + 0.217 * js::pow(clamp((y - 1.925) / 1.825, 0., 1.), 1.53);
            [x, y, mix(z + offset, front, turn) - depth]
        }
    };
    let skin = S(0.);
    let strip = |mat: Finish, color: f64, x0: f64, x1: f64, base: &dyn Fn(f64) -> f64, top: &dyn Fn(f64) -> f64, n: f64| {
        m.patch(
            mat,
            color,
            &(|u: f64, v: f64| {
                let x = mix(x0, x1, u);
                skin(x, mix(base(x), top(x), v))
            }),
            n,
            6.,
        );
    };
    let width = 1.36;
    let mullion = -0.672;
    let bottom = 2.116;
    let top = 2.974;
    strip(SATIN, SILVER, -half, half, &|_: f64| 1.119, &(|_: f64| 1.182), 40.);
    for d in SIDES {
        strip(SATIN, SILVER, d * (width - 0.004), d * half, &|_: f64| 1.182, &roof, 10.);
    }
    // The top destination box and two headlamp pots share one dark panel.
    let bezel = |x: f64| 3.578 - 0.076 * js::pow(x / 1.234, 2.) - 0.142 * js::pow(x / 1.234, 16.);
    for d in SIDES {
        strip(SATIN, SILVER, d * 1.234, d * width, &|_: f64| 3.054, &roof, 4.);
    }
    strip(SATIN, SILVER, -1.234, 1.234, &|_: f64| 3.054, &(|_: f64| 3.096), 36.);
    strip(SATIN, SILVER, -1.234, 1.234, &bezel, &roof, 36.);
    strip(CARBON, BLACK, -1.234, 1.234, &|_: f64| 3.096, &bezel, 36.);
    m.round(TRIM, rgb(0x343b42), &S(0.015), 0., 3.269, 0.482, 0.257, 0.019, 5.);
    m.sticker(INK, PLACARD.service, &S(0.025), 0., 3.269, -0.441, 0.221);
    // Gold face panel with radiused bottom corners in the stainless cowl.
    strip(LACQUER, GOLD, -width, width, &|_: f64| 1.182, &(|_: f64| 2.004), 32.);
    for d in SIDES {
        m.patch(
            SATIN,
            SILVER,
            &(|u: f64, v: f64| {
                let x = width - 0.116 * (1. - u);
                let h = 0.116 * (1. - js::sqrt(1. - u * u));
                S(0.006)(d * x, 1.182 + v * h)
            }),
            8.,
            1.,
        );
        m.patch(
            SATIN,
            SILVER,
            &(|u: f64, v: f64| {
                let y = mix(2.004, 3.054, v);
                S(0.005)(d * (width - u * 0.107 * v), y)
            }),
            3.,
            6.,
        );
    }
    strip(CARBON, BLACK, -width, width, &|_: f64| 2.004, &(|_: f64| bottom), 36.);
    strip(CARBON, BLACK, -width, width, &|_: f64| top, &(|_: f64| 3.054), 36.);
    let lights = [[-1.217, -0.749], [-0.592, 1.205]];
    let mut start = -width;
    for [a, b] in lights {
        strip(CARBON, BLACK, start, a, &|_: f64| bottom, &(|_: f64| top), 9.);
        let center = (a + b) / 2.;
        let h = top - bottom;
        let w = b - a;
        // The front bends inside the height of the light, so the frame does too.
        let bent = |w: f64, h: f64, r: f64, at: Surface| {
            let corners = rounded(center, bottom + (top - bottom) / 2., w, h, r, 6.);
            let mut out = vec![];
            for (i, p) in corners.iter().enumerate() {
                let q = corners[(i + 1) % corners.len()];
                let n = if i % 7 == 6 { 12. } else { 1. };
                out.extend(js::range(0., n).map(|k| at(mix(p[0], q[0], k / n), mix(p[1], q[1], k / n))));
            }
            out
        };
        let outer = bent(w + 0.03, h + 0.03, 0.001, &S(0.004));
        m.loft(RUBBER, BLACK, &outer, &bent(w - 0.038, h - 0.038, 0.047, &S(-0.008)), true);
        m.patch(PANE, rgb(0x34495a), &(|u: f64, v: f64| S(-0.007)(mix(a, b, u), mix(bottom, top, v))), 16., 6.);
        start = b;
    }
    strip(CARBON, BLACK, start, width, &|_: f64| bottom, &(|_: f64| top), 6.);
    // Close the front and roof flange, keeping the full glazing unobstructed.
    m.patch(
        SATIN,
        SILVER,
        &(|u: f64, v: f64| {
            let x = half * js::sin((u - 0.5) * js::PI);
            let y = roof(x);
            [x, y, mix(skin(x, y)[2], front, v)]
        }),
        36.,
        2.,
    );
    m.patch(
        TRIM,
        rgb(0x4d5458),
        &(|u: f64, v: f64| {
            let x = mix(-half, half, u);
            [x, 1.119, mix(skin(x, 1.119)[2], front, v)]
        }),
        36.,
        1.,
    );
    let belt = 1.596;
    m.patch(CARBON, rgb(0x17151a), &(|u: f64, v: f64| S(0.009)(2.184 * (u - 0.5), belt + 0.108 * (v - 0.5))), 18., 1.);
    for d in SIDES {
        lamps(m, &S, rear, d);
    }
    badge(m, &S, belt);
    // The two atlas slots have different heights, but the lettering on the
    // two ends of a set has identical physical proportions.
    let plate = if rear { PLACARD.tail_number } else { PLACARD.number };
    let scale = plate[2] / plate[3] * PLACARD.number[3] / PLACARD.number[2];
    m.sticker(GLYPH, plate, &S(0.015), 1.004, 1.829, -0.334 * scale, 0.126);
    m.sticker(GLYPH, PLACARD.operator, &S(0.015), -0.993, 1.829, -0.471, 0.12);
    let seam = S(0.018);
    m.tube(
        RUBBER,
        rgb(0x090a0c),
        &[seam(-1.244, 1.184), seam(mullion, 1.184), seam(mullion, 1.945), seam(mullion, 2.569), seam(mullion, 3.054)],
        0.008,
        6.,
        false,
    );
    // The escape leaf has a separate return, recessed internal panel and
    // vertical pull. Keep the silver grip clear of the driver's wide pane.
    if m.detailed {
        let back = S(-0.046);
        m.sheet(DESK, rgb(0xbabbaf), &back, -1.34, f.floor, 0.02, 2.099, None);
        m.ring_with(RUBBER, rgb(0x1f2327), &back, -1.006, 1.622, 0.628, 0.893, 0.024, 0.014, &S(-0.062), js::max(0.001, 0.024 - 0.014), 5.);
        m.ring(RAIL, rgb(0x777d80), &S(-0.063), -1.006, 1.622, 0.592, 0.86, 0.024, 0.018);
        m.tube(
            RAIL,
            rgb(0xd7d9d9),
            &[[-0.769, 1.712, z + 0.101], [-0.769, 1.753, z + 0.164], [-0.769, 2.012, z + 0.164], [-0.769, 2.055, z + 0.101]],
            0.014,
            8.,
            false,
        );
        m.box_(DESK, rgb(0x353a40), [0.378, 2.082, z + 0.212], [1.856, 0.037, 0.309]);
        m.sheet(DESK, rgb(0x3a3e42), &back, 0.02, 1.169, 1.318, 2.076, None);
        for d in SIDES {
            m.rod(RAIL, rgb(0x767976), [-1.007 + d * 0.241, 1.986, z + 0.095], [-1.007 + d * 0.241, 1.986, z + 0.108], 0.009, 8., 0.009, true);
        }
    }
    // Single parked pantograph wiper at the lower edge of the wide pane.
    let arm = S(0.046);
    m.wiper(arm(0.56, 1.851), [arm(-0.371, 2.146), arm(0.196, 2.134)], || {
        m.rod(RUBBER, BLACK, S(0.002)(0.56, 1.851), S(0.039)(0.56, 1.851), 0.034, 10., 0.034, true);
        m.rod(TRIM, rgb(0x282629), arm(0.56, 1.851), arm(-0.107, 2.129), 0.012, 8., 0.012, true);
        m.rod(TRIM, rgb(0x464143), arm(0.55, 1.83), arm(0.191, 1.991), 0.01, 8., 0.01, true);
        m.rod(RUBBER, BLACK, arm(-0.371, 2.146), arm(0.196, 2.134), 0.011, 8., 0.011, true);
    });
    apron(m, g, z);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::{fleet::get_train_spec, shell::car_space};

    #[test]
    fn fixed_head_and_arms_leave_two_open_sides() {
        let f = get_train_spec("K9", None);
        let g = car_space(&f, true);
        for (detailed, distant) in [(true, false), (false, false), (false, true)] {
            let m = CoachMesh::new(detailed, distant, false);
            apron(&m, &g, -f.length / 2. + 0.117);
            let body = m.take().body;
            assert!(body.indices.len() / 3 <= if distant { 852 } else { 1092 });
            // Project the actual triangles along the track. Edge-on faces
            // have no projected area; a solid cap behind the arms does.
            let covered = |x: f32, y: f32| {
                body.indices.chunks_exact(3).any(|t| {
                    let p = [0_usize, 1, 2].map(|k| body.vertices[t[k] as usize].position);
                    let cross = [0_usize, 1, 2].map(|i| {
                        let [a, b, _] = p[i];
                        let [u, v, _] = p[(i + 1) % 3];
                        (u - a) * (y - b) - (v - b) * (x - a)
                    });
                    cross.iter().sum::<f32>().abs() > 1e-9 && (cross.iter().all(|&c| c >= 0.) || cross.iter().all(|&c| c <= 0.))
                })
            };
            assert!(covered(0., 0.827) && covered(0., 0.53));
            for d in [-1., 1.] {
                assert!(covered(d * 0.236, 0.765) && covered(d * 0.38, 0.71));
                for x in [0.25, 0.31, 0.37] {
                    for y in [0.46, 0.53, 0.58] {
                        assert!(!covered(d * x, y), "blocked at {} {y}", d * x);
                    }
                }
            }
        }
    }
}
