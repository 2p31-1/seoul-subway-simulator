//! src/train/conventional.ts
#![allow(non_snake_case)]
use crate::js;
use crate::operators::{Operator, Slot, book, paint};
use crate::train::geometry::*;
use crate::train::intercity::{self, CarModel, IntercityCar, Railcar, cross, minus, normalize};
use crate::train::util::*;

// Representative consists and roof equipment. Korail specifies a 143 m
// six-car ITX. The split among individual cars is an estimate.
// https://info.korail.com/info/contents.do?key=1507
// https://railway.or.kr/Papers_Conference/201702/pdf/KSR2017S245.pdf
// Passing views at 08:36 and 09:12 https://www.youtube.com/watch?v=0OUkAdWoBJQ
// https://ameblo.jp/usagidaira88/entry-12847538589.html
// https://yamacyan77.seesaa.net/article/200806article_7.html
// https://kotsushokai.livedoor.blog/archives/18055989.html
const IVORY: f64 = rgb(0xe4e2da);
const BLUE: f64 = rgb(0x195ca7);
const SCARLET: f64 = rgb(0xd6253a);
const STEEL: f64 = rgb(0xa6a8ac);
const COAL: f64 = rgb(0x272b34);
const GLASS: f64 = rgb(0x213744);

/// 자세한 모형(express/itx.rs)과 같은 값. 모형이 바뀔 때 차체의 색이 달라지지 않는다.
const ITX_RED: f64 = rgb(0xd3253c);
const MASK: f64 = rgb(0x303440);
const LIP: f64 = rgb(0xebeae4);
const SILVER: f64 = rgb(0x9ea8b2);
const SMOKE: f64 = rgb(0x273844);
const FLUTE: Finish = Finish::new([0.42, 0.72, 0., 0.]);
const GLAZE: Finish = Finish::new([0.11, 0.20, 0., 0.]);
/// 뒤에서만 켜지는 등. 셰이더(shaders/look.rs의 `TAIL_ONLY`)가 앞에서는 끈다.
const TAIL_ONLY: Finish = Finish::new([0.2, 0., 6., 0.]);

fn chassis(m: &CoachMesh, spacing: f64) {
    for s in SIDES {
        m.bogie(s * spacing);
        m.box_(ALLOY, rgb(0x484a4e), [0., 0.64, s * 2.72], [2.38, 0.61, 4.58]);
    }
    m.box_(RUBBER, COAL, [0., 0.65, 0.], [1.8, 0.52, 0.79]);
}

/// Whose wordmark the locomotive and its coaches wear. They have a slot of
/// their own, and share the one of the commuter trains while it is empty.
pub(in crate::train) fn lettering() -> Operator {
    let own = book().get(Operator::Intercity).own(Slot::Word).is_some();
    if own { Operator::Intercity } else { Operator::Rail }
}

// No. 8224 hauling a Mugunghwa. The recessed lamps sit above a solid
// blue buffer beam with two hose loops and a central coupler.
// https://yamacyan77.up.seesaa.net/00402266N000000002/8222_mug_1213.jpg
pub(super) fn locomotive(m: &CoachMesh) {
    chassis(m, 5.18);
    m.box_(PAINT, BLUE, [0., 1.04, 0.], [2.98, 0.54, 18.61]);
    m.box_(PAINT, IVORY, [0., 1.86, 0.], [3., 1.11, 18.62]);
    m.box_(PAINT, IVORY, [0., 2.84, 0.], [3., 0.86, 16.86]);
    m.box_(ALLOY, rgb(0x666771), [0., 3.56, 0.], [2.53, 0.58, 16.93]);
    for s in SIDES {
        let side = side_at(s * 1.514);
        // Blue sloping eaves and ventilation grilles above the white flank.
        m.quad(PAINT, BLUE, [1.5 * s, 3.26, -7.77], [1.5 * s, 3.26, 7.77], [1.23 * s, 3.85, 7.49], [1.23 * s, 3.85, -7.49], None, None, None);
        paint(m, lettering(), Slot::Word, &(|x: f64, y: f64| side(-s * x, y)), 0., 2.35, 3.2, 0.74);
        for end in SIDES {
            m.sheet(PAINT, rgb(0x97999b), &side, end * 5.94, 1.22, end * 6.8, 3.22, None);
            m.sheet(PAINT, IVORY, &side_at(s * 1.524), end * 5.98, 1.26, end * 6.76, 3.21, None);
            let door = side_at(s * 1.535);
            m.round(WINDOW, GLASS, &door, end * 6.37, 2.9, 0.33, 0.51, 0.054, 2.);
            m.sheet(ALLOY, COAL, &door, end * 6.07, 2.05, end * 6.12, 2.24, None);
            for z in [5.9, 6.84] {
                m.sheet(TRIM, STEEL, &door, end * z, 1., end * (z + 0.033), 2.51, None);
            }
            m.sheet(TRIM, COAL, &side, end * 5.94, 0.83, end * 6.83, 1.24, None);
            for y in [0.88, 1.04, 1.20] {
                m.sheet(ALLOY, STEEL, &door, end * 6.01, y, end * 6.77, y + 0.034, None);
            }
            for j in js::range(0., 5.) {
                let z = end * (4.56 + j * 0.18);
                m.quad(
                    RUBBER,
                    COAL,
                    [1.49 * s, 3.32, z],
                    [1.49 * s, 3.32, z + 0.13],
                    [1.29 * s, 3.74, z + 0.13],
                    [1.29 * s, 3.74, z],
                    None,
                    None,
                    None,
                );
            }
        }
        let face = |offset: f64| move |x: f64, y: f64| [x, y, s * (9.32 - (y - 2.41) * 0.61 + offset)];
        m.sheet(PAINT, rgb(0xe44148), &face(0.), -1.5, 2.41, 1.5, 3.82, None);
        m.sheet(RUBBER, COAL, &face(0.014), -1.29, 2.79, 1.29, 3.82, None);
        m.sheet(ALLOY, rgb(0x6a7076), &face(0.029), -1.285, 3.62, 1.285, 3.82, None);
        m.box_(PAINT, BLUE, [0., 0.65, s * 8.65], [2.97, 0.31, 1.31]);
        m.box_(RUBBER, COAL, [0., 0.46, s * 9.13], [2.61, 0.19, 0.55]);
        for h in SIDES {
            m.quad(
                PAINT,
                rgb(0xe44148),
                [h * 1.51, 2.41, s * 7.62],
                [h * 1.51, 2.41, s * 9.32],
                [h * 1.5, 3.82, s * 8.46],
                [h * 1.25, 3.82, s * 7.43],
                None,
                None,
                None,
            );
            m.sheet(PAINT, IVORY, &side_at(h * 1.514), s * 7.35, 2.41, s * 7.87, 3.26, None);
            m.sheet(WINDOW, rgb(0x385160), &face(0.028), h * 0.02, 2.84, h * 1.23, 3.63, None);
            m.rod(RUBBER, COAL, face(0.046)(h * 0.52, 2.75), face(0.046)(h * 0.79, 3.48), 0.019, 4., 0.019, true);
            let front = flat_at(s * 9.328);
            m.sheet(PAINT, rgb(0x992534), &front, h * 0.68, 1.39, h * 1.28, 1.72, None);
            m.sheet(RUBBER, rgb(0x462635), &flat_at(s * 9.34), h * 0.72, 1.43, h * 1.24, 1.67, None);
            for x in [0.84, 1.11] {
                m.round(ALLOY, STEEL, &flat_at(s * 9.35), h * x, 1.55, 0.19, 0.19, 0.094, 2.);
                m.round(
                    if s < 0. && x == 0.84 { LIGHT } else { RUBBER },
                    if s < 0. && x == 0.84 { rgb(0xfff2cf) } else { rgb(0x532c36) },
                    &flat_at(s * 9.36),
                    h * x,
                    1.55,
                    0.14,
                    0.14,
                    0.069,
                    2.,
                );
            }
            m.box_(RUBBER, COAL, [h * 0.92, 1.02, s * 9.37], [0.51, 0.33, 0.29]);
            m.tube(
                RUBBER,
                rgb(0x191c20),
                &[
                    [h * 1.09, 1., s * 9.52],
                    [h * 1.17, 0.47, s * 9.61],
                    [h * 0.96, 0.31, s * 9.63],
                    [h * 0.65, 0.48, s * 9.62],
                    [h * 0.52, 1.04, s * 9.54],
                ],
                0.048,
                5.,
                false,
            );
            m.box_(ALLOY, STEEL, [h * 0.52, 1.06, s * 9.47], [0.105, 0.09, 0.23]);
            m.sheet(RUBBER, COAL, &face(0.026), h * 0.39, 2.48, h * 0.49, 2.57, None);
        }
        m.sheet(PAINT, rgb(0x8b2935), &face(0.019), -0.165, 2.42, 0.165, 2.72, None);
        m.round(if s < 0. { LED } else { RUBBER }, if s < 0. { rgb(0xfff1d1) } else { COAL }, &face(0.035), 0., 2.56, 0.19, 0.19, 0.09, 2.);
        paint(m, lettering(), Slot::Word, &(|x: f64, y: f64| [s * x, y, s * 9.34]), 0., 2.07, 1.6, 0.37);
        // Fleet number 8224, with twin lower lamp clusters.
        let digit = |x: f64, y: f64| [x, y, s * 9.35];
        for (i, bars) in ["abcdefg", "abged", "abged", "fgbc"].into_iter().enumerate() {
            let i = i as f64;
            for (j, [x, y, w, h]) in [
                [0., 0.16, 0.09, 0.02],
                [0.07, 0.09, 0.02, 0.08],
                [0.07, 0., 0.02, 0.08],
                [0., 0., 0.09, 0.02],
                [0., 0., 0.02, 0.08],
                [0., 0.09, 0.02, 0.08],
                [0., 0.08, 0.09, 0.02],
            ]
            .into_iter()
            .enumerate()
            {
                if !bars.contains(char::from(b'a' + j as u8)) {
                    continue;
                }
                let a = s * (i * 0.127 - 0.24 + x);
                m.sheet(PAINT, COAL, &digit, a, 1.56 + y, a + s * w, 1.56 + y + h, None);
            }
        }
        m.box_(RUBBER, COAL, [0., 0.85, s * 9.49], [0.59, 0.44, 0.52]);
        m.box_(ALLOY, rgb(0x414448), [0., 0.85, s * 9.75], [0.41, 0.33, 0.066]);
        m.box_(RUBBER, COAL, [s * 0.075, 0.85, s * 9.784], [0.16, 0.215, 0.009]);
        m.box_(ALLOY, rgb(0x4b5359), [0., 0.33, s * 9.18], [2.81, 0.32, 0.51]);
        m.box_(ALLOY, rgb(0x50535b), [0., 3.94, s * 2.28], [1.31, 0.22, 3.13]);
        for j in js::range(0., 4.) {
            m.box_(RUBBER, COAL, [s * 0.79, 4.06, -2.72 + 1.76 * j], [0.17, 0.39, 0.17]);
        }
        m.box_(ALLOY, STEEL, [s * 0.79, 4.26, 0.], [0.04, 0.04, 5.65]);
    }
    m.pantograph(5.56, -1., 3.87);
    m.box_(ALLOY, COAL, [0., 4.01, -5.92], [1.34, 0.24, 2.74]);
}

fn saloon(m: &CoachMesh, itx: bool, cab: bool, last: bool) {
    let end = if cab { 12.25 } else { 11.75 };
    let start = if cab { -8.65 } else { -end + 0.26 };
    let z1 = end - 0.26;
    let half = if itx { 1.56 } else { 1.55 };
    chassis(m, if cab { 8.45 } else { 8.18 });
    m.body(start, z1, 2. * half, 3.7, if itx { ITX_RED } else { IVORY }, 0.96);
    if !last {
        m.box_(RUBBER, COAL, [0., 2.06, end - 0.14], [1.85, 2.56, 0.28]);
    }
    if !cab {
        m.box_(RUBBER, COAL, [0., 2.06, -end + 0.14], [1.85, 2.56, 0.28]);
    }
    for s in SIDES {
        let at = |extra: f64| side_at(s * (half + extra * 0.49));
        let side = at(0.02);
        m.sheet(PAINT, if itx { MASK } else { SCARLET }, &at(0.01), start, if itx { 0.96 } else { 1.89 }, z1, 3.04, None);
        if itx {
            let z0 = if cab { -5.43 } else { start };
            m.sheet(FLUTE, SILVER, &side, z0, 0.90, z1, 1.74, None);
            m.sheet(PAINT, LIP, &at(0.033), z0, 1.74, z1, 1.89, None);
            for j in js::range(0., 5.) {
                m.sheet(FLUTE, rgb(0x7b8591), &at(0.033), z0, 0.90 + j * 0.168, z1, 0.981 + j * 0.168, None);
            }
            if cab {
                paint(m, Operator::Intercity, Slot::WordOnDark, &at(0.05), -7.14, 1.489, -s * 0.66, 0.247);
                m.quad(PAINT, LIP, side(z0, 1.89), side(z0 - 1.39, 0.90), side(z0, 0.90), side(z0 + 0.28, 1.89), None, None, None);
                m.quad(PAINT, ITX_RED, side(start, 1.85), side(start, 3.04), side(-7.18, 3.04), side(-8.54, 1.85), None, None, None);
            }
        } else {
            m.sheet(PAINT, BLUE, &side, start, 3.04, z1, 3.24, None);
            paint(m, lettering(), Slot::Word, &(|x: f64, y: f64| at(0.031)(s * (7.55 - x), y)), 0., 1.46, 1.62, 0.38);
        }
        let n = if cab {
            8.
        } else if itx {
            10.
        } else {
            12.
        };
        let left = if cab { -6.36 } else { -8.71 };
        let right = 8.71;
        for j in js::range(0., n) {
            let z = mix(left, right, j / (n - 1.));
            let w = if itx { 1.59 } else { 1.29 };
            if itx {
                // 창틀과 유리 한 장. 자세한 모형의 중간 단계와 같다.
                m.round(PAINT, MASK, &at(0.034), z, 2.39, w, 0.92, 0.139, 1.);
                m.round(intercity::SALOON, SMOKE, &at(0.045), z, 2.39, w - 0.076, 0.844, 0.139, 1.);
                continue;
            }
            m.round(RUBBER, rgb(0x121921), &at(0.034), z, 2.47, w, 0.944, 0.1, 1.);
            m.sheet(WINDOW, GLASS, &at(0.045), z - w / 2. + 0.056, 2.057, z + w / 2. - 0.056, 2.886, None);
            m.sheet(MONITOR, rgb(0xf9e6be), &at(0.054), z - w / 2. + 0.09, 2.776, z + w / 2. - 0.09, 2.842, None);
            m.sheet(
                intercity::SALOON,
                if j % 4. == 1. { rgb(0x454d52) } else { rgb(0x5c615e) },
                &at(0.054),
                z - w / 2. + 0.08,
                2.22,
                z + w / 2. - 0.08,
                2.743,
                None,
            );
            for x in SIDES {
                m.sheet(RUBBER, rgb(0x263440), &at(0.066), z + x * w * 0.27 - 0.135, 2.105, z + x * w * 0.27 + 0.135, 2.32, None);
            }
        }
        for end_sign in SIDES {
            let z = if end_sign < 0. && cab { -8.05 } else { end_sign * (end - 0.99) };
            if itx {
                // 골판과 흰 띠는 문짝에서도 이어진다. 양옆의 문틀만 검다.
                for x in SIDES {
                    m.sheet(RUBBER, rgb(0x12151b), &at(0.056), z + x * 0.494 - 0.024, 0.90, z + x * 0.494 + 0.024, 3.22, None);
                }
                m.round(intercity::SALOON, SMOKE, &at(0.073), z, 2.323, 0.328, 0.65, 0.108, 1.);
                continue;
            }
            m.sheet(RUBBER, COAL, &at(0.056), z - 0.5, 1., z + 0.5, 3.11, None);
            m.sheet(PAINT, BLUE, &at(0.065), z - 0.45, 1.06, z + 0.45, 3.09, None);
            m.round(WINDOW, rgb(0x17232a), &at(0.073), z, 2.445, 0.49, 0.77, 0.1, 1.);
            m.sheet(ALLOY, STEEL, &at(0.075), z - 0.41, 1.13, z + 0.41, 1.19, None);
        }
        m.box_(ALLOY, STEEL, [0., 3.79, s * 5.04], [1.68, 0.27, 3.71]);
        m.box_(ALLOY, rgb(0x797e83), [0., 3.938, s * 5.04], [1.32, 0.036, 2.79]);
    }
}

pub(super) fn coach(m: &CoachMesh) {
    saloon(m, false, false, false);
}

pub(super) fn tail(m: &CoachMesh) {
    saloon(m, false, false, true);
    m.round(RUBBER, COAL, &flat_at(11.51), 0., 2.28, 1.15, 2.15, 0.18, 2.);
    m.round(ALLOY, STEEL, &flat_at(11.53), 0., 2.28, 1.04, 2.03, 0.15, 2.);
    m.round(RUBBER, COAL, &flat_at(11.55), 0., 2.59, 0.54, 0.84, 0.11, 2.);
    m.round(WINDOW, GLASS, &flat_at(11.57), 0., 2.59, 0.48, 0.78, 0.09, 2.);
    m.box_(ALLOY, COAL, [0., 0.92, 11.58], [0.56, 0.32, 0.32]);
    for s in SIDES {
        m.round(RUBBER, COAL, &flat_at(11.51), s * 1.18, 1.53, 0.195, 0.195, 0.097, 2.);
        m.round(MONITOR, rgb(0xff1723), &flat_at(11.53), s * 1.18, 1.53, 0.153, 0.153, 0.076, 2.);
        m.box_(ALLOY, COAL, [s * 0.88, 0.89, 11.47], [0.48, 0.26, 0.27]);
        m.tube(
            RUBBER,
            rgb(0x161a21),
            &[[s * 0.94, 0.91, 11.58], [s * 0.84, 0.51, 11.66], [s * 0.61, 0.42, 11.68], [s * 0.37, 0.84, 11.6]],
            0.044,
            5.,
            false,
        );
    }
}

// Iksan rear cab. Split coupler fairing, twin louvred vents, two
// recessed cylinders per lens and the single wiper parked diagonally.
// https://dynamic-media-cdn.tripadvisor.com/media/photo-o/08/d5/73/29/itx.jpg
// https://info.korail.com/crosseditor_u/binary/images/000001/ITX_SM.jpg
pub(super) fn itx_cab(m: &CoachMesh) {
    saloon(m, true, true, false);
    let section = |a: f64, y: f64, offset: f64| {
        let width = 1.56 - 0.29 * js::max(0., 1.37 - y) - 1.46 * js::pow(js::max(0., y - 3.18), 2.);
        let tip = -12.15 + 0.26 * js::max(0., 1.23 - y) + 0.55 * js::max(0., y - 1.26) + 0.47 * js::max(0., y - 1.89);
        [(width + offset) * js::sin(a), y, -8.61 + (tip + 8.61 - offset) * js::cos(a)]
    };
    let levels = [0.59, 0.86, 1.26, 1.62, 1.89, 2.39, 2.93, 3.18, 3.36, 3.52, 3.64, 3.69];
    let band = |y: f64| {
        let limit = js::min(1.57, 0.73 + js::max(0., y - 1.62) * 0.53);
        let mut a = js::range(0., 15.).map(|j| section((j - 7.) * limit / 7., y, 0.)).collect::<Vec<_>>();
        for k in [1., 2.] {
            let t = mix(limit, js::PI / 2., k / 2.);
            a.insert(0, section(-t, y, 0.));
            a.push(section(t, y, 0.));
        }
        a
    };
    let rows = levels.iter().copied().map(band).collect::<Vec<_>>();
    // Keep the highlights continuous across the painted fairing and
    // around the sweep back from the windscreen to each side window.
    let tangent = |a: V, b: V| normalize(minus(b, a));
    let normals = rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let i = i as f64;
            row.iter()
                .copied()
                .enumerate()
                .map(|(j, p)| {
                    let j = j as f64;
                    {
                        let across = tangent(at(row, j - 1.).copied().unwrap_or(p), at(row, j + 1.).copied().unwrap_or(p));
                        let up = tangent(
                            at(&rows, i - 1.).and_then(|l| at(l, j)).copied().unwrap_or(p),
                            at(&rows, i + 1.).and_then(|l| at(l, j)).copied().unwrap_or(p),
                        );
                        normalize(cross(across, up))
                    }
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    for i in js::range(1., rows.len() as f64) {
        let a = &rows[(i - 1.) as usize];
        let b = &rows[i as usize];
        let lo = &normals[(i - 1.) as usize];
        let hi = &normals[i as usize];
        for j in js::range(0., 18.) {
            let red = i <= 3. || j < 2. || j >= 16.;
            m.quad(
                PAINT,
                if red { ITX_RED } else { MASK },
                a[j as usize],
                a[(j + 1.) as usize],
                b[(j + 1.) as usize],
                b[j as usize],
                None,
                Some(&[lo[j as usize], lo[(j + 1.) as usize], hi[(j + 1.) as usize], hi[j as usize]]),
                None,
            );
        }
    }
    for y in [0.59, 3.69] {
        let a = band(y);
        let centre = [0., y, -8.61];
        for i in js::range(0., 18.) {
            m.tri(PAINT, if y < 1. { COAL } else { MASK }, a[i as usize], a[(i + 1.) as usize], centre);
        }
    }
    let windshield = |pad: f64| {
        move |u: f64, v: f64| {
            let a = (u - 0.5) * (1.47 - 0.12 * v + pad * 0.04);
            section(a, 2.27 + v * 1.06 + pad * (v - 0.5) * 0.12, 0.026 - pad * 0.014)
        }
    };
    m.patch(RUBBER, rgb(0x161a21), &windshield(1.), 10., 4.);
    m.patch(GLAZE, SMOKE, &windshield(0.), 10., 4.);
    let cover = |a: f64, y: f64| section(a, y, 0.031);
    for [a, b] in [[0.59, 0.86], [0.86, 1.26], [1.26, 1.62], [1.62, 1.89], [1.89, 2.17]] {
        m.sheet(RUBBER, COAL, &cover, -0.006, a, 0.006, b, None);
    }
    m.patch(RUBBER, COAL, &(|u: f64, v: f64| cover((u - 0.5) * 1.06, 2.17 + 0.013 * v)), 10., 1.);
    m.sheet(ALLOY, STEEL, &cover, -0.125, 1.13, -0.02, 1.23, None);
    m.tube(
        RUBBER,
        COAL,
        &[0., 0.25, 0.5, 0.75, 1.].into_iter().map(|t| section(0.54 * t, 2.23 + 0.56 * t, 0.064)).collect::<Vec<_>>(),
        0.025,
        4.,
        false,
    );
    m.tube(RUBBER, COAL, &[0., 0.5, 1.].into_iter().map(|t| section(0.51 + 0.05 * t, 2.46 + 0.71 * t, 0.072)).collect::<Vec<_>>(), 0.016, 4., false);
    for s in SIDES {
        let lens = |size: f64, offset: f64| {
            move |u: f64, v: f64| {
                let a = 0.925 + (u - 0.5) * size;
                section(s * a, 2.12 + (a - 0.925) * 0.79 + (v - 0.5) * size * 0.74 * js::sin(u * js::PI), offset)
            }
        };
        m.patch(RUBBER, rgb(0x171c27), &lens(0.96, 0.04), 9., 3.);
        // 안쪽이 전조등, 바깥쪽이 후미등이다. 지름과 색은 자세한 모형과 같다.
        for (a, d, lamp) in [(0.78, 0.250, LIGHT), (1.05, 0.152, TAIL_ONLY)] {
            let pane = |offset: f64| move |x: f64, y: f64| section(s * (a + 0.33 * x), 2.12 + (a - 0.925) * 0.79 + y, offset);
            m.round(ALLOY, rgb(0x747981), &pane(0.067), 0., 0., d + 0.05, d + 0.05, d * 0.5 + 0.025, 2.);
            m.round(lamp, rgb(0xfff3d5), &pane(0.081), 0., 0., d, d, d * 0.5, 2.);
        }
        m.round(RUBBER, rgb(0x7c1830), &cover, s * 0.195, 0.9, 0.176, 0.266, 0.088, 2.);
        for j in js::range_to(-3., 3.) {
            let h = 0.9 + j * 0.031;
            let w = 0.079 * js::sqrt(1. - j * j / 16.);
            m.sheet(RUBBER, rgb(0x22181c), &(|x: f64, y: f64| section(x, y, 0.044)), s * 0.195 - w, h, s * 0.195 + w, h + 0.013, None);
        }
        m.ring_with(RUBBER, COAL, &cover, s * 0.38, 1.86, 0.139, 0.08, 0.018, 0.011, &cover, 0.007, 1.);
    }
}

pub(super) fn itx_coach(m: &CoachMesh) {
    saloon(m, true, false, false);
}

pub(super) fn itx_power(m: &CoachMesh) {
    itx_coach(m);
    m.pantograph(-9.12, 1., 3.65);
}

fn car(length: f64, model: CarModel, reverse: bool) -> IntercityCar {
    IntercityCar { length, model, reverse }
}
pub fn mugunghwa() -> Vec<IntercityCar> {
    let coaches = [car(23.5, CarModel::Coach, false); 5];
    [&[car(19.58, CarModel::Locomotive, false)][..], &coaches, &[car(23.5, CarModel::Tail, false)]].concat()
}
pub fn itx() -> Vec<IntercityCar> {
    use CarModel::{ItxCab, ItxCoach, ItxPower};
    vec![
        car(24.5, ItxCab, false),
        car(23.5, ItxPower, false),
        car(23.5, ItxCoach, false),
        car(23.5, ItxCoach, true),
        car(23.5, ItxPower, true),
        car(24.5, ItxCab, true),
    ]
}
