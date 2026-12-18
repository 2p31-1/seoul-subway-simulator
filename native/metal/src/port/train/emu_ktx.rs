//! src/train/emu-ktx.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::geometry::*;
use crate::train::intercity::{CarModel, IntercityCar, Railcar};
use crate::train::util::*;

// Overall dimensions incl. couplers and the 3.15 m body width:
// https://info.korail.com/info/contents.do?key=1505
// https://info.korail.com/info/contents.do?key=2731
// The intermediate car pitch absorbs the coupling gaps. Sections and
// window spacing are visual estimates for the original silver liveries.
const CAB_LENGTH: f64 = 26.25;
const HALF: f64 = 1.575;

const SKIN: f64 = HALF - 0.022;

const MASK: f64 = rgb(0x172330);
const GLAZING: f64 = rgb(0x284156);
const SEAL: f64 = rgb(0x252a31);
const GOLD: f64 = rgb(0xe7bf79);

// Offset from the tip, half width, roof above rail and lower skirt.
// type Section=[number,number,number,number]

const EUM: [Rect; 12] = [
    [0., 0.47, 1.11, 0.54],
    [0.09, 0.74, 1.22, 0.49],
    [0.27, 0.96, 1.36, 0.43],
    [0.62, 1.10, 1.56, 0.40],
    [1.12, 1.18, 1.72, 0.38],
    [1.85, 1.30, 2.01, 0.38],
    [2.75, 1.42, 2.56, 0.42],
    [3.65, 1.51, 3.14, 0.60],
    [4.6, 1.56, 3.61, 0.86],
    [5.55, HALF, 3.94, 0.96],
    [6.55, HALF, 4.07, 0.96],
    [7.7, HALF, 4.08, 0.96],
];

const CHEONG: [Rect; 12] = [
    [0., 0.42, 1.03, 0.50],
    [0.12, 0.70, 1.17, 0.46],
    [0.30, 0.91, 1.29, 0.42],
    [0.77, 1.07, 1.54, 0.38],
    [1.31, 1.17, 1.69, 0.37],
    [2.15, 1.27, 1.88, 0.37],
    [3.12, 1.40, 2.34, 0.40],
    [4.16, 1.51, 2.97, 0.54],
    [5.22, 1.56, 3.56, 0.79],
    [6.22, HALF, 3.91, 0.96],
    [7.24, HALF, 4.06, 0.96],
    [8.2, HALF, 4.08, 0.96],
];

// Eum's fine gold piping follows the upper edge of the windows. The
// original Cheongryong sets have a wider wave under the window band.
// https://www.chosun.com/national/weekend/2021/01/16/WYLCBWHZTZGXBIJSPHL6KERBBI/
// https://www.hyundaimotorgroup.com/ko/news/CONT0000000000145297
// Front and three-quarter photographs. Both noses have a recessed
// opening beside the centre seam, below the swept lamp clusters.
// https://www.mt.co.kr/estate/2022/10/17/2022101708221277428
// https://www.hochgeschwindigkeitszuege.com/suedkorea/ktx-eum.php
// https://www.chosun.com/national/transport-environment/2024/04/22/ZEYYPOXP5VG3JLO3R7CXD6ME6M/
// https://www.fnnews.com/news/202405011449528425
fn shell(m: &CoachMesh, length: f64, cab: bool, dragon: bool) {
    let profile = if dragon { CHEONG } else { EUM };
    let silver = if dragon { rgb(0xb4ccdf) } else { rgb(0x97b1d6) };
    let start = -length / 2.;
    let shift = if dragon { 0.5 } else { 0. };
    let mut sections = if cab {
        [&profile[..], &[[8.55 + shift, HALF, 4.08, 0.96], [9.7 + shift, HALF, 4.08, 0.96], [10.4 + shift, HALF, 4.08, 0.96]][..]].concat()
    } else {
        vec![[0.15, HALF, 4.08, 0.96]]
    };
    sections.push([length - 0.15, HALF, 4.08, 0.96]);
    let colors = [
        rgb(0x455360),
        rgb(0x72869c),
        silver,
        if dragon { GOLD } else { silver },
        MASK,
        if dragon { MASK } else { GOLD },
        silver,
        silver,
        silver,
        silver,
    ];
    let outline = |[d, w, h, b]: Rect, side: f64| {
        let z = start + d;
        let span = h - b;
        let edge = if dragon { 0.59 } else { 0.66 };
        let top = h - js::min(edge, span * 0.23);
        let step = if cab { clamp((d - 7.7 - shift) / 2.7, 0., 1.) } else { 1. };
        let band = js::min(top - 0.14, 1.84 + 0.63 * (1. - step));
        let taper = if cab { clamp(1. - d / 1.35, 0., 1.) } else { 0. };
        let at = |f: f64, y: f64| [side * js::min(SKIN, w) * f, y, z + taper * (0.035 * f * f + 0.05 * js::max(0., 0.67 - y))];
        vec![
            at(0., b),
            at(0.86, b + span * 0.036 * taper),
            at(1., b + span * (0.10 + 0.13 * taper)),
            at(1., band - (if dragon { 0.17 } else { 0.044 }) * (if cab { clamp((d - 3.) / 2., 0.07, 1.) } else { 1. })),
            at(1., band),
            at(1., top - 0.047),
            at(1., top),
            at(0.96, h - (h - top) * 0.50),
            at(0.84, h - (h - top) * 0.18),
            at(0.52, h - (h - top) * 0.04),
            at(0., h),
        ]
    };
    for side in SIDES {
        let mut p = outline(sections[0], side);
        for j in js::range(1., sections.len() as f64) {
            let q = outline(sections[j as usize], side);
            for i in js::range(0., colors.len() as f64) {
                let c = if cab && i >= 3. && i <= 5. && sections[(j - 1.) as usize][0] < (if dragon { 2.15 } else { 1.85 }) {
                    silver
                } else {
                    colors[i as usize]
                };
                let weights = if i == 2. {
                    Some(&[0.54, 1., 1., 0.54][..])
                } else if i == 4. {
                    Some(&[0.62, 1., 1., 0.62][..])
                } else {
                    None
                };
                if side > 0. {
                    m.quad(PAINT, c, p[i as usize], p[(i + 1.) as usize], q[(i + 1.) as usize], q[i as usize], None, None, weights);
                } else {
                    m.quad(PAINT, c, q[i as usize], q[(i + 1.) as usize], p[(i + 1.) as usize], p[i as usize], None, None, weights);
                }
            }
            p = q;
        }
    }
    for index in [0., sections.len() as f64 - 1.] {
        let row = sections[index as usize];
        let center = [0., (row[2] + row[3]) / 2., start + row[0]];
        for side in SIDES {
            let mut path = outline(row, side);
            if (index == 0.) == (side > 0.) {
                path.reverse();
            }
            for j in js::range(1., path.len() as f64) {
                m.tri(PAINT, if index == 0. && cab { silver } else { SEAL }, path[(j - 1.) as usize], path[j as usize], center);
            }
        }
    }
}

fn windscreen(m: &CoachMesh, dragon: bool) {
    let profile = if dragon { CHEONG } else { EUM };
    let start = -CAB_LENGTH / 2.;
    let dz = if dragon { 0.5 } else { 0. };
    let crown = |d: f64, u: f64, lift: f64| {
        let j = profile.iter().position(|p| p[0] >= d).unwrap() as f64;
        let a = profile[(j - 1.) as usize];
        let b = profile[j as usize];
        let t = (d - a[0]) / (b[0] - a[0]);
        let w = js::min(SKIN, mix(a[1], b[1], t));
        let h = mix(a[2], b[2], t);
        let drop = js::min(if dragon { 0.59 } else { 0.66 }, (h - mix(a[3], b[3], t)) * 0.23);
        let r = js::abs(u);
        let f = if r < 0.52 {
            r * 0.04 / 0.52
        } else if r < 0.84 {
            0.04 + (r - 0.52) * 0.14 / 0.32
        } else {
            0.18 + (r - 0.84) * 0.32 / 0.12
        };
        [w * u, h - drop * f + lift, start + d]
    };
    let panel =
        |a: f64, b: f64, left: f64, right: f64, lift: f64| move |u: f64, v: f64| crown(mix(a, b, u) + dz, (v * 2. - 1.) * mix(left, right, u), lift);
    m.patch(RUBBER, MASK, &panel(1.61, 6.12, 0.72, 0.56, 0.034), 10., 6.);
    m.patch(RUBBER, rgb(0x0d151c), &panel(2.65, 5.22, 0.58, 0.51, 0.074), 6., 4.);
    m.patch(WINDOW, GLAZING, &panel(2.78, 5.06, 0.54, 0.47, 0.093), 6., 4.);
    m.patch(WINDOW, rgb(0x415f74), &panel(4.73, 5.05, 0.48, 0.47, 0.103), 1., 4.);
    m.patch(LED, rgb(0xf3fcff), &panel(5.55, 5.79, 0.132, 0.13, 0.071), 1., 2.);
    for side in SIDES {
        let lens = |u: f64, v: f64| crown(1.79 + dz + u * 0.81, side * (0.60 - 0.026 * u) + (v - 0.5) * (0.12 + u * 0.053), 0.083);
        m.patch(WINDOW, rgb(0x40525c), &lens, 3., 1.);
        for i in js::range(0., 4.) {
            m.patch(
                if i >= 2. { LIGHT } else { LED },
                rgb(0xebfbff),
                &(|u: f64, v: f64| {
                    let [x, y, z] = lens((i + 0.07 + u * 0.86) / 4., 0.09 + v * 0.82);
                    [x, y + 0.011, z]
                }),
                1.,
                1.,
            );
        }
        let arm = [crown(2.84 + dz, side * 0.12, 0.119), crown(3.24 + dz, side * 0.36, 0.119), crown(4.40 + dz, side * 0.45, 0.119)];
        m.tube(RUBBER, SEAL, &arm, 0.022, 4., false);
        for x in [0.16, 0.25] {
            m.patch(RUBBER, rgb(0x0e1519), &(|u: f64, v: f64| crown(1.84 + dz + 0.48 * u, side * x + (v - 0.5) * 0.04, 0.066)), 2., 1.);
        }
        // Flush inspection covers follow the taper instead of projecting
        // square boxes out of the nose at a fixed lateral coordinate.
        let flank = |d: f64, y: f64| {
            let j = profile.iter().position(|p| p[0] >= d).unwrap() as f64;
            let a = profile[(j - 1.) as usize];
            let b = profile[j as usize];
            [side * (mix(a[1], b[1], (d - a[0]) / (b[0] - a[0])) + 0.009), y, start + d]
        };
        m.ring_with(RUBBER, rgb(0x485465), &flank, 1.92 + dz, 0.99, 0.66, 0.42, 0.055, 0.023, &flank, 0.032, 1.);
        m.ring_with(RUBBER, rgb(0x485465), &flank, 2.59 + dz, 1.55, 0.71, 0.39, 0.055, 0.023, &flank, 0.032, 1.);
    }
    // Split cover ahead of the two lamp clusters.
    let seam = profile[4];
    let [d, w, h, b] = seam;
    m.patch(RUBBER, SEAL, &(|u: f64, v: f64| crown(d + (u - 0.5) * 0.043, (v * 2. - 1.) * 0.99, 0.035)), 1., 16.);
    for side in SIDES {
        m.box_(RUBBER, SEAL, [side * w, (h + b) / 2., start + d], [0.035, h - b - 0.21, 0.042]);
    }
    let bottom = profile[0][3];
    m.box_(RUBBER, SEAL, [0., (profile[0][2] + bottom) / 2., start + 0.003], [0.018, 0.50, 0.006]);
    m.round(RUBBER, rgb(0x0a131b), &(|x: f64, y: f64| [x, y, start]), -0.083, bottom + 0.143, 0.166, 0.129, 0.041, 2.);
    m.rod(ALLOY, rgb(0x505766), [-0.065, bottom + 0.14, start + 0.023], [-0.147, bottom - 0.028, start + 0.022], 0.02, 5., 0.02, true);
    m.patch(RUBBER, SEAL, &(|u: f64, v: f64| crown(0.005 + u * (d - 0.01), (v - 0.5) * 0.018, 0.022)), 9., 1.);
    if !dragon {
        lettering(m, &(|x: f64, y: f64| crown(1.18 + (y - 1.95) * 1.1, x * 0.68, 0.032)), 1., 0.72, false);
    }
}

// Small slanted lettering, built as part of the side mesh. Read from
// left to right on either side without adding a texture or a draw call.
fn lettering(m: &CoachMesh, face: Surface, side: f64, z: f64, dragon: bool) {
    let point = |x: f64, y: f64| face(z - side * (x + 0.21 * y) * 0.27, 1.95 + y * 0.27);
    let stroke = |x: f64, y: f64, u: f64, v: f64, w: f64, color: f64| {
        let d = w * 0.5 / js::hypot(&[u - x, v - y]);
        let a = (v - y) * d;
        let b = (x - u) * d;
        m.quad(PAINT, color, point(x - a, y - b), point(x + a, y + b), point(u + a, v + b), point(u - a, v - b), None, None, None);
    };
    stroke(0., 0., 0., 1., 0.24, rgb(0x234f94));
    stroke(0.03, 0.42, 0.85, 0.94, 0.22, rgb(0x234f94));
    stroke(0.14, 0.54, 0.83, 0.05, 0.22, rgb(0x234f94));
    stroke(0.88, 0.88, 1.86, 0.88, 0.23, rgb(0x234f94));
    stroke(1.38, 0.9, 1.38, 0., 0.24, rgb(0x234f94));
    stroke(1.94, 0.94, 2.8, 0.06, 0.21, rgb(0x234f94));
    stroke(1.84, 0.06, 2.98, 1.17, 0.19, rgb(0xc53242));
    if dragon {
        stroke(3.15, 1., 3.58, 1., 0.16, rgb(0x234f94));
        stroke(3., 0.78, 3.72, 0.78, 0.16, rgb(0x234f94));
        stroke(3.36, 0.79, 3.04, 0.45, 0.16, rgb(0x234f94));
        stroke(3.36, 0.79, 3.67, 0.45, 0.16, rgb(0x234f94));
        stroke(3.86, 1., 3.86, 0.46, 0.16, rgb(0x234f94));
        stroke(3.62, 0.65, 3.88, 0.65, 0.16, rgb(0x234f94));
        stroke(4.18, 0.99, 5., 0.99, 0.16, rgb(0x234f94));
        stroke(4.93, 0.98, 4.93, 0.77, 0.16, rgb(0x234f94));
        stroke(4.2, 0.77, 5., 0.77, 0.16, rgb(0x234f94));
        stroke(4.24, 0.75, 4.24, 0.55, 0.16, rgb(0x234f94));
        stroke(4.19, 0.55, 5., 0.55, 0.16, rgb(0x234f94));
        stroke(4.04, 0.39, 5.1, 0.39, 0.16, rgb(0x234f94));
        stroke(4.41, 0.56, 4.41, 0.4, 0.16, rgb(0x234f94));
        stroke(4.75, 0.56, 4.75, 0.4, 0.16, rgb(0x234f94));
        for x in [3.48, 4.59] {
            for s in SIDES {
                stroke(x - 0.35, 0.18, x, 0.18 + s * 0.17, 0.11, rgb(0x234f94));
                stroke(x, 0.18 + s * 0.17, x + 0.35, 0.18, 0.11, rgb(0x234f94));
            }
        }
    } else {
        for s in SIDES {
            stroke(3.02, 0.5, 3.36, 0.5 + s * 0.39, 0.135, rgb(0x234f94));
            stroke(3.36, 0.5 + s * 0.39, 3.7, 0.5, 0.135, rgb(0x234f94));
            stroke(4.2, 0.76, 4.54, 0.76 + s * 0.21, 0.12, rgb(0x234f94));
            stroke(4.54, 0.76 + s * 0.21, 4.88, 0.76, 0.12, rgb(0x234f94));
            stroke(4.54 + s * 0.36, 0.29, 4.54 + s * 0.36, 0., 0.135, rgb(0x234f94));
        }
        stroke(3.91, 1., 3.91, 0., 0.16, rgb(0x234f94));
        stroke(4.05, 0.425, 5.03, 0.425, 0.12, rgb(0x234f94));
        for y in [0., 0.25] {
            stroke(4.13, y, 4.97, y, 0.12, rgb(0x234f94));
        }
    }
}

fn coach(m: &CoachMesh, length: f64, cab: bool, dragon: bool, pickup: bool) {
    shell(m, length, cab, dragon);
    if cab {
        windscreen(m, dragon);
    }
    let begin = -length / 2.;
    let end = length / 2.;
    let shift = if dragon { 0.5 } else { 0. };
    let front = begin + (if cab { 6.65 + shift } else { 3.55 });
    let back = end - 3.55;
    m.bogie(front);
    m.bogie(back);
    m.box_(ALLOY, rgb(0x566878), [0., 0.69, (front + back) / 2.], [2.87, 0.58, back - front - 3.38]);
    for side in SIDES {
        let face = side_at(side * (SKIN + 0.009));
        let view = side_at(side * HALF);
        if cab {
            let t = begin + shift;
            m.quad(
                WINDOW,
                rgb(0x385061),
                [side * 1.54, 2.46, t + 3.89],
                [side * 1.574, 2.94, t + 4.67],
                [side * 1.574, 3.03, t + 5.43],
                [side * 1.574, 2.55, t + 5.36],
                None,
                None,
                None,
            );
            m.box_(RAIL, rgb(0x738392), [side * 1.56, 1.37, t + 5.68], [0.026, 0.42, 0.036]);
            m.quad(RUBBER, SEAL, face(t + 5.66, 1.58), face(t + 5.70, 1.58), face(t + 7.63, 3.33), face(t + 7.58, 3.33), None, None, None);
            lettering(m, &view, side, t + 7.12 + side * 0.72, dragon);
        }
        let door = begin + (if cab { 8.52 + shift } else { 1.62 });
        for z in [door, end - 1.62] {
            m.ring_with(RUBBER, SEAL, &face, z, 2.29, 0.98, 2.29, 0.135, 0.043, &face, 0.09, 1.);
            m.round(WINDOW, GLAZING, &view, z, 2.68, 0.56, 0.57, 0.10, 1.);
            m.sheet(ALLOY, rgb(0xc1ccd3), &view, z - 0.29, 1.77, z - 0.063, 1.816, None);
        }
        let first = door + 1.22;
        let last = end - 2.91;
        let windows = if cab {
            if dragon { 11. } else { 12. }
        } else if dragon {
            18.
        } else {
            19.
        };
        let pitch = (last - first) / (windows - 1.);
        for i in js::range(0., windows) {
            let z = first + pitch * i;
            m.round(WINDOW, rgb(0x273f4e), &face, z, 2.60, pitch * 0.81, 0.82, 0.12, 1.);
            m.sheet(MONITOR, if i % 4. == 1. { rgb(0x597284) } else { rgb(0x83969e) }, &view, z - pitch * 0.344, 2.37, z + pitch * 0.344, 2.91, None);
            m.sheet(MONITOR, rgb(0xc0cccf), &view, z - pitch * 0.28, 2.91, z + pitch * 0.28, 2.96, None);
        }
    }
    for z in (if cab { vec![end - 0.075] } else { vec![begin + 0.075, end - 0.075] }).iter().copied() {
        m.box_(RUBBER, SEAL, [0., 2.39, z], [2.52, 2.8, 0.15]);
    }
    m.box_(ALLOY, rgb(0x8195a4), [0., 4.11, if cab { 3.51 } else { 0. }], [1.5, 0.11, 3.6]);
    if cab {
        m.box_(ALLOY, rgb(0x434d57), [0., 4.11, begin + 8.91 + shift], [1.16, 0.141, 1.27]);
        for z in [10.64, 11.51] {
            m.rod(PAINT, rgb(0xb1bed2), [0., 4.08, begin + z], [0., 4.25, begin + z], 0.109, 7., 0.063, true);
        }
    }
    if pickup {
        m.pantograph(-7.7, 1., 4.08);
    }
}

fn pitch(dragon: bool) -> f64 {
    let count = if dragon { 8. } else { 6. };
    ((if dragon { 199.1 } else { 150.5 }) - 2. * CAB_LENGTH) / (count - 2.)
}
pub(super) fn car(m: &CoachMesh, dragon: bool, cab: bool, pickup: bool) {
    coach(m, if cab { CAB_LENGTH } else { pitch(dragon) }, cab, dragon, pickup)
}
pub(super) fn formation(dragon: bool) -> Vec<IntercityCar> {
    let cars = if dragon { 8. } else { 6. };
    js::range(0., cars)
        .map(|i| {
            let end = js::min(i, cars - i - 1.);
            IntercityCar {
                length: if end == 0. { CAB_LENGTH } else { pitch(dragon) },
                model: CarModel::Emu { dragon, cab: end == 0., pickup: end == 1. },
                reverse: i >= cars / 2.,
            }
        })
        .collect()
}
