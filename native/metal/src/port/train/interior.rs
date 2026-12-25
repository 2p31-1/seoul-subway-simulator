//! src/train/interior.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::airport_interior::airport_interior;
use crate::train::automated::open_end;
use crate::train::cushion_data::{BACK as BACK_CUSHION, PAN as PAN_CUSHION};
use crate::train::express_interior::express_interior;
use crate::train::fleet::TrainSpec;
use crate::train::gangway::{glazed_end, open_gangway, walk_through};
use crate::train::geometry::*;
use crate::train::light_ceiling::{light_ceiling, rail_spans, strap_clearance};
use crate::train::light_rail_interior::{light_rail_bench, wheel_seats};
use crate::train::partition::{cab_wall, ceiling_start, driverless, open_front};
use crate::train::printing::{PLACARD, SCREEN};
use crate::train::saloon_profile::{Trim, light_rail_profile, saloon_profile};
use crate::train::seoul_saloon::seoul_saloon;
use crate::train::shell::CarSpace;
use crate::train::util::*;
use crate::train::woojin_interior::{charging_bay, woojin_bench};

const INOX: f64 = rgb(0xe0e3e1);

const DARK: f64 = rgb(0x24282c);

const IVORY: f64 = rgb(0xebe8e1);

// A thin formed end panel surrounding an actual glazing cut-out.
// The opening is smaller in the curved armrests of the two third-rail fleets.
fn divider(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, s: f64, z: f64) {
    let point = |depth: f64, height: f64, dist: f64| [s * (g.half - depth), f.floor + height, z + dist];
    let skin_color = if f.code == "M" {
        rgb(0x514036)
    } else if f.code == "H" {
        rgb(0xe2bf92)
    } else if f.code == "G" {
        rgb(0xf0dcd7)
    } else {
        IVORY
    };
    let skin = if f.code == "M" || f.code == "H" { PLANK } else { LINING };
    let wide = "CYFZ".contains(&*f.code);
    let oedo = f.code == "E";
    if !m.detailed {
        m.fill(
            skin,
            skin_color,
            &|d, h| point(d, h, 0.),
            &[[0.116, 0.114], [0.56, 0.145], [0.66, 0.219], [0.639, 0.554], [0.54, 0.915], [0.407, 1.049], [0.116, 1.09]],
        );
        return;
    }
    let [lo, hi] = if f.code == "G" {
        [0.411, 0.946]
    } else if f.code == "M" {
        [0.48, 1.015]
    } else if f.code == "H" {
        [0.216, 0.997]
    } else if oedo {
        [0.319, 1.008]
    } else if wide {
        [0.164, 1.047]
    } else {
        [0.473, 0.764]
    };
    let has_glass = wide || oedo || "GMH".contains(&*f.code);
    let outer = |h: f64| {
        let t = (h - 0.112) / 0.978;
        0.666 - 0.116 * t * t - 0.066 * js::pow(t, 4.) - 0.139 * js::pow(t, 14.) - 0.123 * js::pow(1. - js::min(1., t * 7.), 3.)
    };
    let edge = if wide {
        0.0265
    } else if oedo {
        0.071
    } else {
        0.022
    };
    let shape = |h: f64| {
        let t = js::max(0., js::min(1., (h - lo) / (hi - lo)));
        let right = outer(h) - edge;
        let round = js::sqrt(js::max(0., 1. - js::pow(2. * t - 1., 2.)));
        let rect = js::sqrt(js::max(0., 1. - js::pow(2. * t - 1., 12.)));
        let mut width = 0.;
        if has_glass {
            if f.code == "G" {
                width = 0.21 * round;
            } else if f.code == "M" {
                width = (0.086 + 0.178 * t) * round;
            } else if f.code == "H" {
                width = (0.197 + 0.134 * t) * rect;
            } else if oedo {
                width = 0.306 * rect;
            } else {
                width = (right - 0.195) * rect;
            }
        }
        [js::max(0.153, right - width), right]
    };
    let mut heights = vec![0.112, 0.138, 0.167, 0.211, 0.285, 0.4, 0.51, 0.61, 0.743, 0.886, 0.974, 1.028, 1.061, 1.078, 1.09];
    if has_glass {
        for j in js::range_to(0., 16.) {
            heights.push(lo + (hi - lo) * (0.5 - 0.5 * js::cos(js::PI * j / 16.)));
        }
    }
    heights.sort_by(f64::total_cmp);
    heights.dedup();
    let ys = heights;
    let edge_at = |d: f64| {
        let rim = ys.iter().copied().map(|h| point(outer(h), h, d)).collect::<Vec<_>>();
        [&[point(0.117, 0.112, d)][..], &rim[..], &[point(0.117, 1.09, d)][..]].concat()
    };
    m.loft(RAIL, rgb(0xa2a7ac), &edge_at(-0.011), &edge_at(0.011), true);
    for k in SIDES {
        let depth = k * 0.011;
        let inner = ys.iter().copied().map(|y| point(shape(y)[0], y, depth)).collect::<Vec<_>>();
        let outer_edge = ys.iter().copied().map(|y| point(shape(y)[1], y, depth)).collect::<Vec<_>>();
        m.loft(skin, skin_color, &ys.iter().copied().map(|y| point(0.117, y, depth)).collect::<Vec<_>>(), &inner, false);
        m.loft(skin, skin_color, &outer_edge, &ys.iter().copied().map(|y| point(outer(y), y, depth)).collect::<Vec<_>>(), false);
    }
    m.tube(RAIL, INOX, &edge_at(0.), 0.013, 7., true);
    if has_glass {
        let aperture = ys.iter().copied().filter(|&y| y >= lo - 0.00001 && y <= hi + 0.00001).collect::<Vec<_>>();
        let left = aperture.iter().copied().map(|y| point(shape(y)[0], y, 0.)).collect::<Vec<_>>();
        let right = aperture.iter().copied().map(|y| point(shape(y)[1], y, 0.)).collect::<Vec<_>>();
        m.loft(if f.code == "G" { PANE } else { FRIT }, rgb(0xb8c9cd), &left, &right, false);
        let lip = [&left[..], &right[1..right.len() - 1].iter().rev().copied().collect::<Vec<_>>()[..]].concat();
        m.tube(RUBBER, rgb(0x2e3230), &lip, 0.0096, 6., true);
        for k in SIDES {
            m.tube(RAIL, INOX, &lip.iter().copied().map(|[x, y, z]| [x, y, z + k * 0.009]).collect::<Vec<_>>(), 0.0038, 4., true);
        }
    }
}

// Individual contoured seats with a recessed seam between cushions.
fn bench(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, s: f64, a: f64, b: f64) {
    if f.code == "K5" {
        return woojin_bench(m, f, s, a, b);
    }
    let count = js::max(1., js::round((b - a) / 0.457));
    let step = (b - a) / count;
    let x = |d: f64| s * (g.half - d);
    let floor = f.floor;
    m.box_(LINING, rgb(0x756f68), [x(0.297), floor + 0.305, (a + b) / 2.], [0.346, 0.134, b - a]);
    m.box_(RAIL, rgb(0xc2c8ca), [x(0.431), floor + 0.338, (a + b) / 2.], [0.272, 0.031, b - a + 0.014]);
    let seat = [
        [0.15, 0.371],
        [0.478, 0.371],
        [0.551, 0.378],
        [0.589, 0.393],
        [0.606, 0.422],
        [0.593, 0.442],
        [0.558, 0.454],
        [0.444, 0.447],
        [0.265, 0.427],
        [0.175, 0.429],
    ];
    let back = [
        [0.209, 0.401],
        [0.247, 0.446],
        [0.246, 0.507],
        [0.202, 0.705],
        [0.184, 0.773],
        [0.157, 0.811],
        [0.12, 0.807],
        [0.116, 0.777],
        [0.116, 0.409],
    ];
    if m.detailed {
        for j in js::range(0., count) {
            let z = mix(a, b, j / count);
            let end = mix(a, b, (j + 1.) / count);
            let seoul = f.code.starts_with("K");
            let priority = seoul && count <= 4.;
            let pink = seoul && !priority && j == (if s > 0. { 0. } else { count - 1. });
            let fabric = if pink {
                rgb(0xe275a0)
            } else if priority {
                rgb(0x9d6b96)
            } else {
                f.seat
            };
            m.upholstered_pad(PAN_CUSHION, fabric, s, g.half, floor, z, end);
            m.upholstered_pad(BACK_CUSHION, if pink || priority { fabric } else { f.back }, s, g.half, floor, z, end);
            if seoul {
                m.tube(
                    RAIL,
                    INOX,
                    &[[x(0.143), floor + 0.805, z], [x(0.23), floor + 0.45, z], [x(0.546), floor + 0.452, z], [x(0.604), floor + 0.412, z]],
                    0.009,
                    7.,
                    false,
                );
                if pink {
                    m.sheet(VINYL, rgb(0xce6893), &top_at(floor + 0.004), x(0.61), z, x(0.91), end, None);
                }
            }
        }
    } else {
        // Retain the original low-detail extrusions in the unoccupied cars.
        for (profile, color) in [(&seat[..], f.seat), (&back[..], f.back)] {
            let row = |z: f64| profile.iter().copied().map(|[d, y]| [x(d), floor + y, z]).collect::<Vec<_>>();
            m.loft(UPHOLSTERY, color, &row(a), &row(b), false);
        }
    }
    divider(m, f, g, s, a - 0.005);
    divider(m, f, g, s, b + 0.005);
    if !m.detailed {
        return;
    }
    // S-curved brushed steel stanchions terminate at the luggage rack.
    let poles = if count > 5. {
        vec![a + step * 2., b - step * 2.]
    } else if count >= 3. {
        vec![(a + b) / 2.]
    } else {
        vec![]
    };
    let rack = g.half * 0.54;
    for z in poles.iter().copied() {
        let p = [
            [x(0.437), floor + 0.337, z],
            [x(0.571), floor + 0.324, z],
            [x(0.629), floor + 0.342, z],
            [x(0.672), floor + 0.393, z],
            [x(0.683), floor + 0.591, z],
            [x(0.685), floor + 0.831, z],
            [x(0.657), floor + 1.081, z],
            [x(0.608), floor + 1.32, z],
            [s * rack, floor + 1.738, z],
        ];
        m.tube(RAIL, INOX, &p, 0.015, 8., false);
        m.sleeve(RAIL, rgb(0xbabfc2), [s * rack, floor + 1.745, z], 0.021, 0.018, 0.025, 9.);
    }
    for z in [a, b] {
        m.rod(RAIL, INOX, [x(0.119), floor + 1.755, z], [s * rack, floor + 1.755, z], 0.013, 7., 0.013, true);
    }
    m.rod(RAIL, INOX, [s * rack, floor + 1.745, a], [s * rack, floor + 1.745, b], 0.018, 10., 0.018, true);
    m.tube(
        RAIL,
        INOX,
        &[[x(0.115), floor + 1.748, a], [s * rack, floor + 1.757, a], [s * rack, floor + 1.757, b], [x(0.116), floor + 1.748, b]],
        0.009,
        7.,
        false,
    );
    for k in js::range(1., 7.) {
        let h = mix(rack, g.half - 0.124, k / 7.);
        m.rod(RAIL, rgb(0xbabfc2), [s * h, floor + 1.753, a], [s * h, floor + 1.753, b], 0.006, 5., 0.006, false);
    }
    for z in [a, b] {
        let shape = [[rack - 0.031, 1.735], [g.half - 0.12, 1.717], [g.half - 0.12, 2.012], [g.half - 0.274, 1.884], [rack, 1.848]];
        m.fill(LINING, rgb(0xe2e0dc), &(|x: f64, y: f64| [s * x, floor + y, z]), &shape);
    }
    // Fit genuine 2:1 landscape cards along the inclined upper rail. Leave
    // narrow unprinted margins rather than stretching the design into the bay.
    let n = js::max(1., js::round((b - a) / 0.564));
    let pitch = (b - a) / n;
    let width = js::min(0.538, pitch - 0.018);
    let height = width * 0.5;
    let angle = js::atan2(0.172, 0.211);
    let u = js::sin(angle) * height * 0.5;
    let v = js::cos(angle) * height * 0.5;
    let top = x(0.243 + u);
    let bottom = x(0.243 - u);
    let yc = floor + 1.9185;
    m.quad(
        LINING,
        rgb(0xd8d7d2),
        [top + s * 0.005, yc + v, a],
        [top + s * 0.005, yc + v, b],
        [bottom + s * 0.005, yc - v, b],
        [bottom + s * 0.005, yc - v, a],
        None,
        None,
        None,
    );
    for j in js::range(0., n) {
        let mid = a + (j + 0.5) * pitch;
        let near = mid - width * 0.5;
        let far = mid + width * 0.5;
        let start = if s > 0. { near } else { far };
        let end = if s > 0. { far } else { near };
        m.card(
            STICKER,
            PLACARD.ad[((j + js::floor(a + 10.) + (if s > 0. { 0. } else { 4. })) % 8.) as usize],
            [top, yc + v, start],
            [top, yc + v, end],
            [bottom, yc - v, end],
            [bottom, yc - v, start],
        );
    }
    m.rod(RAIL, INOX, [top, yc + v, a], [top, yc + v, b], 0.006, 6., 0.006, true);
    m.rod(RAIL, INOX, [bottom, yc - v, a], [bottom, yc - v, b], 0.006, 6., 0.006, true);
}

/// The rails overhead: how far from the middle, how high, and from where to where.
fn grab_rails(f: &TrainSpec, g: &CarSpace) -> (f64, f64, [f64; 2]) {
    let lead = if open_end(&*f.code) { g.front + 1.686 } else { ceiling_start(f, g) + (if f.code == "K5" { 0.214 } else { 0.099 }) };
    let end = g.back
        - (if f.code == "Kk" {
            1.686
        } else if f.code == "K5" {
            0.219
        } else {
            0.09
        });
    (js::min(0.571, g.half * 0.455) - 0.054, f.floor + (if f.code == "E" { 1.842 } else { 1.89 }), [lead, end])
}
/// Which straps hang from each of them, by number and place along the car.
fn hung(f: &TrainSpec, [lead, end]: [f64; 2]) -> Vec<[f64; 2]> {
    if f.code == "Kk" {
        return vec![];
    }
    let compact = light_rail_profile(&*f.code).is_some();
    let side_lcd = f.code == "K5" || f.code == "K6" || compact;
    let clear = if compact { strap_clearance(f) } else { 0.25 };
    let count = js::round((end - lead) / 0.346);
    let along = js::range(0., count).map(|j| [j, mix(lead, end, (j + 0.5) / count)]);
    along.filter(|[_, z]| !side_lcd || !f.doors.iter().any(|door| js::abs(door - z) < clear)).collect()
}
/// The foot of the stem of a strap: each hangs a little differently.
fn foot(x: f64, rail_y: f64, z: f64, id: f64) -> [f64; 3] {
    let stem = rail_y - 0.162 - 0.006 * js::sin(id * 2.07) - (if id < 4. { 0.012 } else { 0. });
    [x - 0.01 * js::sin(z * 14.), stem, z + 0.005 * js::cos(z * 3.9)]
}
/// The straps of the Marunouchi and Gimpo cars end in a ring.
fn round_loop(f: &TrainSpec) -> bool {
    f.code == "M" || f.code == "Km"
}
/// The middle of the bar at the foot of every loop.
pub fn plain_straps(f: &TrainSpec, g: &CarSpace) -> Vec<[f64; 3]> {
    let (rail_x, rail_y, ends) = grab_rails(f, g);
    let deep = if round_loop(f) { 0.129 } else { 0.115 };
    let all = SIDES.iter().flat_map(|s| hung(f, ends).into_iter().map(move |[j, z]| foot(s * rail_x, rail_y, z, j)));
    all.map(|[x, y, z]| [x, y - deep, z]).collect()
}

fn handle(m: &CoachMesh, f: &TrainSpec, x: f64, rail_y: f64, z: f64, id: f64) {
    let side = js::sign(x);
    let theta = 0.32 * side + 0.11 * js::cos(z * 5.21) + 0.085 * js::sin(id * 4.15);
    let [cx, stem, cz] = foot(x, rail_y, z, id);
    let point = |a: f64, b: f64| [cx + a * js::cos(theta), stem + b, cz + a * js::sin(theta)];
    let shape = if round_loop(f) {
        js::range(0., 16.).map(|i| [0.063 * js::sin(TAU * i / 16.), -0.065 + 0.066 * js::cos(TAU * i / 16.)]).collect::<Vec<_>>()
    } else {
        vec![
            [-0.017, 0.002],
            [0.017, 0.002],
            [0.063, -0.077],
            [0.069, -0.091],
            [0.066, -0.106],
            [0.055, -0.115],
            [-0.055, -0.115],
            [-0.066, -0.106],
            [-0.069, -0.091],
            [-0.063, -0.077],
        ]
    };
    let grip = light_rail_profile(&*f.code).map(|v| v.strap).unwrap_or(f.grip);
    m.tube(LOOP, grip, &shape.iter().copied().map(|[a, b]| point(a, b)).collect::<Vec<_>>(), 0.0091, 8., true);
    let strap_color = if "MYF".contains(&*f.code) { rgb(0x39312f) } else { rgb(0xe0ddd5) };
    m.box_(STRAP, strap_color, [(cx + x) / 2., (rail_y + stem) / 2., z], [0.012, rail_y - stem, 0.026]);
    m.box_(LOOP, tint(grip, 0.83), [cx, stem + 0.004, cz], [0.033, 0.023, 0.036]);
    m.rod(LOOP, rgb(0x9a9c9a), [cx - 0.011, stem + 0.038, cz], [cx + 0.011, stem + 0.038, cz], 0.0045, 6., 0.0045, true);
    m.sleeve(RAIL, INOX, [x, rail_y, z], 0.015, 0.016, 0.021, 9.);
}

/// The rails and straps of a light rail car, held to the ceiling by curved stems.
fn light_rails(m: &CoachMesh, f: &TrainSpec, rail_x: f64, rail_y: f64, ends: UV, t: f64) {
    let spans = rail_spans(f, ends);
    for s in SIDES {
        let x = s * rail_x;
        for [a, b] in &spans {
            m.rod(RAIL, INOX, [x, rail_y, *a], [x, rail_y, *b], 0.016, 9., 0.016, true);
            let count = js::max(1., js::round((b - a) / 2.));
            for j in js::range_to(0., count) {
                let z = mix(a + 0.05, b - 0.05, j / count);
                let stem: Vec<_> = js::range_to(0., 6.)
                    .map(|i| {
                        let angle = js::PI / 12. * i;
                        [x + s * 0.09 * (1. - js::cos(angle)), rail_y + (t - rail_y) * js::sin(angle), z]
                    })
                    .collect();
                m.tube(RAIL, INOX, &stem, 0.014, 8., false);
                m.rod(RAIL, INOX, [x + s * 0.09, t - 0.02, z], [x + s * 0.09, t, z], 0.032, 10., 0.032, true);
                m.sleeve(RAIL, INOX, [x, rail_y, z], 0.023, 0.016, 0.024, 9.);
            }
        }
        for [j, z] in hung(f, ends) {
            handle(m, f, x, rail_y, z, j);
        }
    }
}

fn overhead(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    // Behind the raked glass of the U Line.
    let front = if f.code == "Kj" { g.shoulder } else { g.front };
    let back = g.back;
    let ceiling = g.ceiling;
    let len = back - front;
    let mid = (back + front) / 2.;
    let (rail_x, rail_y, [lead, end]) = grab_rails(f, g);
    let strip_x = js::min(0.571, g.half * 0.455);
    let t = ceiling - 0.032;
    if light_rail_profile(&*f.code).is_some() {
        light_ceiling(m, f, t, g.half, [lead, end], mid, len);
        if m.detailed {
            light_rails(m, f, rail_x, rail_y, [lead, end], t);
        }
        return;
    }
    let side_lcd = f.code == "K5" || f.code == "K6";
    let interval = js::round((end - lead) / 2.18);
    for s in SIDES {
        let x = s * strip_x;
        if f.code.starts_with("K") {
            m.box_(LINING, if f.code == "K5" { rgb(0xcfd1cd) } else { f.band }, [x + s * 0.11, t - 0.01, mid], [0.036, 0.042, len - 0.11]);
            m.box_(LIGHT, rgb(0xe5f3ff), [x - s * 0.114, t - 0.017, mid], [0.046, 0.022, len - 0.104]);
        }
        m.box_(RAIL, rgb(0xa3a39b), [x, t, mid], [0.192, 0.044, len - 0.104]);
        for i in js::range(0., interval) {
            let a = mix(lead, end, i / interval) + 0.038;
            let v = mix(lead, end, (i + 1.) / interval) - 0.038;
            let col = if f.code == "G" { rgb(0xffeee0) } else { rgb(0xf6f8fd) };
            m.box_(LIGHT, col, [x, t - 0.025, (a + v) / 2.], [0.139, 0.023, v - a]);
            if m.detailed {
                for q in SIDES {
                    m.box_(RAIL, rgb(0x94999a), [x + q * 0.075, t - 0.027, (a + v) / 2.], [0.008, 0.027, v - a]);
                    m.box_(RAIL, rgb(0xc9c9c4), [x, t - 0.021, if q < 0. { a } else { v }], [0.159, 0.037, 0.018]);
                }
            }
        }
        m.box_(LINING, rgb(0xc2c3c0), [s * 0.232, t + 0.011, mid], [0.119, 0.022, len - 0.1]);
        m.box_(RUBBER, rgb(0x52565a), [s * 0.232, t - 0.005, mid], [0.104, 0.013, len - 0.13]);
        for j in js::range(0., 3.) {
            m.box_(RAIL, rgb(0x999da2), [s * (0.198 + j * 0.034), t - 0.012, mid], [0.013, 0.014, len - 0.13]);
        }
        if !m.detailed {
            continue;
        }
        let rail_x = s * rail_x;
        m.rod(RAIL, INOX, [rail_x, rail_y, lead], [rail_x, rail_y, end], 0.016, 9., 0.016, true);
        for [j, z] in hung(f, [lead, end]) {
            handle(m, f, rail_x, rail_y, z, j);
        }
        for j in js::range_to(0., interval) {
            let z = mix(lead, end, j / interval);
            let support = if f.code == "K5" && (j == 0. || j == interval) { 0.526 } else { 0.331 };
            m.tube(RAIL, INOX, &[[rail_x, rail_y, z], [s * (support + 0.063), rail_y + 0.062, z], [s * support, ceiling, z]], 0.014, 7., false);
            m.box_(RAIL, rgb(0xc1c6c8), [s * support, t - 0.009, z], [0.081, 0.044, 0.067]);
            m.sleeve(RAIL, INOX, [rail_x, rail_y, z], 0.023, 0.016, 0.024, 9.);
        }
    }
    if !m.detailed {
        return;
    }
    for i in js::range_to(0., interval * 3.) {
        let z = mix(lead, end, i / (interval * 3.));
        m.box_(RAIL, rgb(0xb4b6b7), [0., t, z], [0.33, 0.01, 0.011]);
    }
    for i in js::range(0., interval) {
        let z = mix(lead, end, (i + 0.51) / interval);
        m.housing(LINING, rgb(0xc2c2bc), [0., t - 0.021, z], [0.347, 0.034, 0.684], 0.018, 'y', 4.);
        m.box_(RUBBER, rgb(0x484b4b), [0., t - 0.042, z], [0.287, 0.016, 0.612]);
        for j in js::range(0., 15.) {
            m.box_(RAIL, rgb(0xbcbeb8), [0., t - 0.051, z - 0.281 + j * 0.04], [0.287, 0.017, 0.018]);
        }
        for d in SIDES {
            m.box_(RAIL, rgb(0xa6a9ab), [d * 0.074, t - 0.063, z], [0.012, 0.007, 0.612]);
        }
        if i % 2. == 0. {
            m.rod(LINING, rgb(0xd6dad6), [0., t - 0.06, z + 0.541], [0., t - 0.014, z + 0.541], 0.071, 12., 0.071, true);
            m.rod(RUBBER, rgb(0x272d30), [0., t - 0.092, z + 0.541], [0., t - 0.053, z + 0.541], 0.038, 12., 0.052, true);
            m.rod(LINING, rgb(0x8f9da6), [0., t - 0.094, z + 0.541], [0., t - 0.089, z + 0.541], 0.013, 8., 0.013, true);
        }
    }
    if side_lcd {
        return;
    }
    if f.code.starts_with("K") {
        // A pair of double-sided LCDs in place of the hanging paper advertisements.
        let display_z = if open_end(&*f.code) { js::min(4.65, f.length / 2. - 2.302) } else { 4.65 };
        for z in [-display_z, display_z] {
            m.housing(DESK, rgb(0x252c33), [0., t - 0.227, z], [1.126, 0.338, 0.09], 0.019, 'z', 4.);
            for s in SIDES {
                m.box_(RAIL, INOX, [s * 0.378, t - 0.054, z], [0.032, 0.12, 0.037]);
                m.sticker(MONITOR, SCREEN.travel, &flat_at(z + s * 0.047), 0., t - 0.227, s * 1.062, 0.299);
            }
        }
        return;
    }
    let count = js::round((end - lead) / 3.37);
    for i in js::range(0., count) {
        let z = mix(lead, end, (i + 0.63) / count);
        let top = ceiling - 0.058;
        let bottom = top - 0.317;
        m.rod(RAIL, INOX, [-0.443, top + 0.008, z], [0.443, top + 0.008, z], 0.018, 8., 0.018, true);
        for s in SIDES {
            m.box_(RAIL, rgb(0xced2d1), [s * 0.313, ceiling - 0.026, z], [0.025, 0.069, 0.027]);
            // Genuine double-sided cards; each face is readable from the aisle.
            m.sticker(
                STICKER,
                PLACARD.ad[((2. * i + (if s > 0. { 3. } else { 2. })) % 8.) as usize],
                &flat_at(z + s * 0.002),
                0.,
                (top + bottom) / 2.,
                s * 0.638,
                0.317,
            );
            m.box_(RAIL, rgb(0xd1d8d8), [s * 0.284, top - 0.004, z], [0.036, 0.037, 0.017]);
        }
        m.box_(RAIL, rgb(0x75807d), [0., bottom, z], [0.648, 0.009, 0.007]);
    }
}

fn end_wall(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, z: f64, side: f64) {
    if walk_through(&f.code) {
        return open_gangway(m, f, g, z, side);
    }
    if f.code == "Kj" {
        return glazed_end(m, f, g, z, side);
    }
    let S = flat_at(z);
    let b = f.floor;
    let w = g.half - 0.112;
    let hi = g.ceiling;
    let shade = rgb(0xe2e2df);
    let y = b + 1.317;
    let lo = y - 0.428;
    let up = y + 0.428;
    m.sheet(LINING, shade, &S, -w, b, w, lo, None);
    m.sheet(LINING, shade, &S, -w, up, w, hi, None);
    m.sheet(LINING, rgb(0xd6d7d0), &S, -w, b, w, b + 0.056, None);
    let [l, r] = [-0.294, 0.294];
    m.sheet(LINING, shade, &S, -w, lo, l, up, None);
    let inner = flat_at(z + 0.012 * side);
    m.ring_with(RAIL, rgb(0xbfc5c9), &S, (l + r) / 2., y, r - l, 0.856, 0.002, 0.019, &inner, 0.027, 3.);
    m.ring_with(RUBBER, DARK, &inner, (l + r) / 2., y, r - l - 0.038, 0.818, 0.027, 0.018, &S, 0.018, 3.);
    m.round(WINDOW, rgb(0x314352), &S, (l + r) / 2., y, r - l - 0.073, 0.782, 0.018, 4.);
    m.sheet(LINING, shade, &S, r, lo, w, up, None);
    m.ring(RAIL, rgb(0x959f9e), &flat_at(z + side * 0.006), 0., b + 0.97, 0.729, 1.934, 0.032, 0.018);
    m.box_(RAIL, INOX, [0.291, b + 0.873, z + side * 0.041], [0.033, 0.4, 0.034]);
    m.box_(RAIL, rgb(0x959c9f), [0., b + 0.113, z + side * 0.011], [0.678, 0.194, 0.016]);
    if m.detailed {
        m.sticker(MONITOR, SCREEN.car_label, &flat_at(z + side * 0.012), side * 0.661, b + 1.831, side * 0.214, 0.097);
        for s in SIDES {
            m.sticker(
                STICKER,
                PLACARD.ad[if s > 0. { 4 } else { 7 }],
                &flat_at(z + side * 0.01),
                s * 0.744,
                b + 1.355,
                side * 0.547,
                0.272,
            );
            m.sticker(STICKER, PLACARD.label, &flat_at(z + side * 0.01), s * 0.744, b + 0.971, side * 0.365, 0.239);
        }
    }
}

/// What stands between the saloon and the windscreen.
fn cab_front(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    if !driverless(&f.code) {
        cab_wall(m, f, g);
    } else if !open_end(&f.code) {
        open_front(m, f, g);
    }
}

pub fn passenger_space(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, cab: bool) {
    let front = g.front;
    let back = g.back;
    let cab_back = g.cab_back;
    let half = g.half;
    let b = f.floor;
    let w = half - 0.11;
    // Interior deck and threshold strips. Directional vinyl reflections are in coatings.ts.
    let floor = top_at(b);
    let compact = light_rail_profile(&*f.code);
    let deck = compact.map(|v| v.deck).unwrap_or(f.deck);
    m.sheet(VINYL, deck, &floor, -w, front, w, back, None);
    if f.code == "KeX" {
        return express_interior(m, f, g, cab);
    }
    let plan = saloon_profile(f);
    if m.distant {
        let moulded = plan.map(|v| v.trim) == Some(Trim::Bucket) || plan.map(|v| v.trim) == Some(Trim::Moulded);
        let material = if plan.map(|v| v.trim) == Some(Trim::Stainless) {
            RAIL
        } else if moulded {
            GEL
        } else {
            UPHOLSTERY
        };
        let color = if plan.map(|v| v.trim) == Some(Trim::Bucket) { Some(rgb(0xe2e3df)) } else { plan.map(|v| v.seat) };
        for s in SIDES {
            for i in js::range(0., f.doors.len() as f64 - 1.) {
                let a = f.doors[i as usize] + f.door_width / 2. + 0.101;
                let v = f.doors[(i + 1.) as usize] - f.door_width / 2. - 0.101;
                m.box_(material, color.unwrap_or(f.seat), [s * (w - 0.251), b + 0.412, (a + v) / 2.], [0.473, 0.073, v - a]);
                m.box_(material, color.unwrap_or(f.back), [s * (w - 0.086), b + 0.607, (a + v) / 2.], [0.141, 0.393, v - a]);
            }
            m.box_(LIGHT, rgb(0xfff7ee), [s * 0.55, g.ceiling - 0.045, (back + cab_back) / 2.], [0.14, 0.034, back - cab_back]);
        }
        if f.code != "Kk" {
            m.sheet(LINING, IVORY, &flat_at(back - 0.028), -w, b, w, g.ceiling, None);
        }
        if !cab || !driverless(&f.code) {
            m.sheet(LINING, IVORY, &flat_at(cab_back), -w, b, w, g.ceiling, None);
        }
        return;
    }
    if f.code == "Ke" {
        return airport_interior(m, f, g, cab);
    }
    if plan.is_some() {
        seoul_saloon(m, f, g, cab);
        if cab {
            cab_front(m, f, g);
        }
        return;
    }
    for s in SIDES {
        // Of the light rail cars, only the floor on the Sillim line is darker along the seats.
        if f.code == "Kn" {
            m.sheet(VINYL, tint(deck, 0.6), &top_at(b + 0.002), s * 0.57, front, s * w, back, None);
        } else {
            if compact.is_none() {
                m.sheet(VINYL, tint(deck, 0.76), &top_at(b + 0.002), s * 0.728, front, s * w, back, None);
            }
            m.sheet(RUBBER, tint(deck, 0.72), &top_at(b + 0.001), s * 0.51, front, s * 0.513, back, None);
        }
        for z in f.doors.iter().copied() {
            let width = f.door_width + 0.077;
            if f.code == "K5" {
                m.sheet(VINYL, rgb(0x366bb2), &top_at(b + 0.004), s * 0.656, z - width / 2., s * w, z + width / 2., None);
            }
            if f.code == "E" {
                m.sheet(VINYL, rgb(0xdfb338), &top_at(b + 0.004), s * 0.691, z - width / 2., s * w, z + width / 2., None);
            }
            m.sheet(VINYL, rgb(0xecc24b), &top_at(b + 0.005), s * (w - 0.049), z - width / 2., s * w, z + width / 2., None);
            if m.detailed && s > 0. {
                let y = b + 0.0025;
                m.ring(RAIL, rgb(0xb9bcbf), &top_at(y), 0., z, 0.893, 0.568, 0.01, 0.009);
                for k in SIDES {
                    m.sheet(RAIL, rgb(0x979ea1), &top_at(y), k * 0.416, z - 0.064, k * 0.381, z + 0.064, None);
                }
            }
        }
        for i in js::range(0., f.doors.len() as f64 - 1.) {
            let a = f.doors[i as usize] + f.door_width / 2. + 0.111;
            let v = f.doors[(i + 1.) as usize] - f.door_width / 2. - 0.111;
            if compact.is_some() {
                light_rail_bench(m, f, s, (a + v) / 2.);
            } else {
                bench(m, f, g, s, a, v);
            }
        }
        let last = f.doors[f.doors.len() - 1] + f.door_width / 2. + 0.111;
        if compact.is_some() {
            if f.code == "Kj" {
                wheel_seats(m, f, g, s);
            }
            if f.code == "Kn" {
                m.housing(
                    GEL,
                    compact.unwrap().seat,
                    [s * (w - 0.059), b + 0.74, (last + back) / 2.],
                    [0.119, 0.135, back - last - 0.226],
                    0.044,
                    'x',
                    4.,
                );
            }
            continue;
        }
        if f.code == "K5" && !cab {
            bench(m, f, g, s, front + 0.17, -last);
        }
        if f.code == "K5" && s < 0. {
            charging_bay(m, f, s, (last + back - 0.17) / 2.);
        } else if s > 0. && back - 0.17 - last > 0.37 {
            bench(m, f, g, s, last, back - 0.17);
        } else {
            m.rod(RAIL, INOX, [s * (w - 0.045), b + 0.824, last], [s * (w - 0.045), b + 0.824, back - 0.16], 0.014, 8., 0.014, true);
            m.rod(RAIL, INOX, [s * (w - 0.045), b + 0.668, last], [s * (w - 0.045), b + 0.668, back - 0.16], 0.014, 8., 0.014, true);
        }
    }
    overhead(m, f, g);
    if f.code != "Kk" {
        end_wall(m, f, g, back - 0.027, -1.);
    }
    if !cab {
        end_wall(m, f, g, cab_back, 1.);
    } else {
        cab_front(m, f, g);
    }
}
