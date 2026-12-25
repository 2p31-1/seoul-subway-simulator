//! src/train/photo/Ko.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// GTX-A, Hyundai Rotem. A001 front, A701 lamps, and the colour break
// around the first passenger doorway. Contours estimated from the photos.
// https://nimage.newsway.co.kr/photo/2023/09/21/20230921000053_0700.jpg
// https://image.chosun.com/sitedata/image/202401/12/2024011202307_0.jpg
// https://www.ekn.kr/mnt/file/202310/2023102601001393500069444.jpg
// https://www.songjs.com/files/attach/images/711144/814/831/1b9e90b2a5b64596a0ab797a39486479.jpg
const SKY: f64 = rgb(0x56a5de);
const WHITE: f64 = rgb(0xf3f3f0);
const ROSE: f64 = rgb(0xd64a96);
const MASK: f64 = rgb(0x121823);
const SEAL: f64 = rgb(0x090d11);

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let s = js::sign(x);
    let S = side_at(x + s * 0.003);
    let b = f.floor;
    let band = |a: f64, z: f64, y: f64, h: f64, c: f64| {
        m.sheet(PAINT, c, &S, a, b + y, z, b + h, None);
    };
    if js::abs(x) < f.width / 2. - 0.01 {
        band(z0, z1, 0.015, 0.754, WHITE);
        band(z0, z1, 1.744, 1.86, ROSE);
        return;
    }
    let cab = js::abs(z0 + f.length / 2. - 0.48) < 0.001;
    let split = z1 - 0.794;
    if cab {
        band(z0, split, -0.225, 0.703, SKY);
        band(z0, split, 0.703, 0.834, ROSE);
        band(z0, split, 1.77, 2.349, SKY);
        band(split, z1, 1.856, 2.349, SKY);
        band(split, z1, -0.225, -0.044, SKY);
        let door = side_at(x - s * 0.01);
        m.sheet(PAINT, SKY, &door, split, b - 0.029, z1 - 0.09, b + 0.748, None);
        m.sheet(PAINT, SKY, &door, split, b + 1.721, z1 - 0.09, b + 1.839, None);
        // Leave the glazing and grab bars on the crew door exposed.
        band(z1 - 0.084, z1, 0.02, 1.853, SKY);
        m.sticker(GLYPH, PLACARD.emblem, &side_at(x + s * 0.008), z1 + 0.038, b + 1.14, -s * 0.153, 0.842);
        return;
    }
    let mid = (z0 + z1) / 2.;
    let len = z1 - z0;
    let edge = f.length / 2. - 4.;
    let near = js::abs(mid) > edge;
    let blue = if near { SKY } else { WHITE };
    let door = f.doors.iter().copied().find(|&d| js::abs(d - f.door_width / 2. - z1) < 0.001);
    if door.is_some() {
        let color = if js::abs(door.unwrap()) > edge { SKY } else { WHITE };
        band(z1, z1 + f.door_width, 1.877, 2.348, color);
        band(z1, z1 + f.door_width, -0.214, -0.013, color);
    }
    band(z0, z1, -0.225, 0.811, blue);
    band(z0, z1, 1.746, 2.349, blue);
    // Two 1.65 m lights and their 330 mm body-colour pillar between doors.
    // https://tech.hyundai-rotem.com/wp-content/uploads/2024/07/6-3.jpg
    let half_window = js::max(0., js::min(len - f.door_width - 0.106, if near { 1.19 } else { 3.63 })) / 2.;
    if half_window > 0.075 {
        band(z0, mid - half_window, 0.811, 1.746, blue);
        band(mid + half_window, z1, 0.811, 1.746, blue);
    } else {
        band(z0, z1, 0.811, 1.746, blue);
    }
    // The blue halftone is densest beside the outer two passenger doors.
    if near || js::abs(mid) < 2. || m.distant {
        return;
    }
    let end = if mid > 0. { z1 } else { z0 };
    let d = if mid > 0. { -1. } else { 1. };
    let coat = side_at(x + s * 0.004);
    for i in js::range(0., 9.) {
        let z = end + d * (0.072 + i * 0.128);
        let r = 0.063 - 0.0058 * i;
        for j in js::range(0., 19.) {
            let y = b - 0.152 + j * 0.13 + i % 2. * 0.065;
            if y > b + 2.27 || (y > b + 0.746 && y < b + 1.81 && js::abs(z - mid) < half_window + 0.07) {
                continue;
            }
            m.quad(PAINT, SKY, coat(z - r, y), coat(z, y + r), coat(z + r, y), coat(z, y - r), None, None, None);
        }
    }
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let h = g.half;
    let b = f.floor;
    let base = b - 0.225;
    let heel = -f.length / 2.;
    let top = g.eave;
    let low = b + 0.807;
    let high = b + 1.958;
    // The front sweeps back to the fixed crew window. Ease the lateral
    // radius into the high rake instead of extending the glazing into the cab.
    let coat = |offset: f64| {
        move |x: f64, y: f64| {
            let r = js::abs(x / h);
            let v = clamp((y - b - 0.12) / (top - b), 0., 1.);
            let bow = 0.31 * r * r + 0.22 * js::pow(r, 5.) + 0.47 * js::pow(r, 15.);
            let z = heel + 0.018 + 0.438 * js::pow(v, 1.29);
            [x, y, mix(z, g.front, bow) - offset]
        }
    };
    let S = coat(0.);
    let cap = |q: f64| top + (f.height - top) * js::pow(js::max(0., 1. - js::pow(q / h, 2.)), 0.29);
    let row = |a: f64, z: f64, width: &dyn Fn(f64) -> f64, color: f64, finish: Finish, depth: f64, steps: f64| {
        let P = coat(depth);
        m.patch(
            finish,
            color,
            &(|u: f64, v: f64| {
                let y = mix(a, z, v);
                P((1. - 2. * u) * width(y), y)
            }),
            if m.detailed { 36. } else { 20. },
            steps,
        );
    };
    let lip = b + 0.079;
    let rim = |y: f64| {
        let rise = clamp((y - lip) / 0.546, 0., 1.);
        0.774 + 0.302 * (1. - js::pow(1. - rise, 1.38)) + 0.219 * clamp((y - lip - 0.546) / 1.73, 0., 1.)
    };
    let clear = |y: f64| {
        let t = clamp((y - low) / (high - low), 0., 1.);
        0.992 + 0.146 * t - 0.052 * js::pow(js::max(0., 1. - js::min(t, 1. - t) * 15.), 2.)
    };
    row(base, lip, &(|_: f64| h), SKY, PAINT, 0., 4.);
    row(lip, low, &rim, MASK, PAINT, 0., 9.);
    row(high, top, &rim, MASK, PAINT, 0., 4.);
    row(low, high, &clear, rgb(0x203748), PANE, 0., 14.);
    for side in SIDES {
        let strip = |a: f64, z: f64, left: &dyn Fn(f64) -> f64, right: &dyn Fn(f64) -> f64, mat: Finish, c: f64, steps: f64| {
            m.patch(
                mat,
                c,
                &(|u: f64, v: f64| {
                    let y = mix(a, z, v);
                    S(side * mix(left(y), right(y), u), y)
                }),
                7.,
                steps,
            );
        };
        strip(lip, top, &rim, &(|_: f64| h), PAINT, SKY, 26.);
        strip(low, high, &clear, &(|y: f64| clear(y) + 0.03), RUBBER, SEAL, 14.);
        strip(low, high, &(|y: f64| clear(y) + 0.03), &rim, PAINT, MASK, 14.);
        let inside = coat(-0.023);
        m.patch(
            TRIM,
            rgb(0x2b313a),
            &(|u: f64, v: f64| {
                let y = mix(low - 0.32, high + 0.32, v);
                inside(side * mix(clear(y), h - 0.075, u), y)
            }),
            8.,
            24.,
        );
        m.patch(
            RUBBER,
            SEAL,
            &(|u: f64, v: f64| {
                let y = mix(low, high, v);
                coat(-0.024 * u)(side * clear(y), y)
            }),
            1.,
            14.,
        );
        let edge = side * rim(top);
        m.patch(
            PAINT,
            SKY,
            &(|u: f64, v: f64| {
                let x = mix(edge, side * h, u);
                S(x, mix(top, cap(x), v))
            }),
            9.,
            2.,
        );
        // Two recessed trapezoidal LED groups per side. The outer cluster
        // lights white at the leading end and the inner cluster red at the tail.
        let y = b + 0.397;
        let block = |a: f64, z: f64, dy: f64, mat: Finish, c: f64, depth: f64| {
            let P = coat(depth);
            m.patch(mat, c, &(|u: f64, v: f64| P(side * (mix(a, z, u) + 0.64 * dy * (2. * v - 1.)), y + dy * (2. * v - 1.))), 6., 2.);
        };
        block(0.307, 0.917, 0.119, RUBBER, SEAL, 0.005);
        block(0.328, 0.895, 0.098, TRIM, rgb(0x272e38), 0.011);
        for inner in [false, true] {
            let on = inner == rear;
            let c = if inner { rgb(0xff2530) } else { rgb(0xfff8e7) };
            let x0 = if inner { 0.348 } else { 0.6 };
            if !m.detailed {
                block(x0, x0 + 0.232, 0.078, if on { LED } else { GEL }, if on { c } else { rgb(0x565862) }, 0.016);
                continue;
            }
            for i in js::range(0., 6.) {
                for j in js::range_to(-1., 1.) {
                    let x = side * (x0 + i * 0.039 + 0.018 + j * 0.033);
                    let q = y + j * 0.052;
                    m.rod(CHROME, rgb(0x9398a1), coat(0.013)(x, q), coat(0.017)(x, q), 0.019, 8., 0.019, true);
                    m.rod(
                        if on { LED } else { GEL },
                        if on {
                            c
                        } else if inner {
                            rgb(0x874340)
                        } else {
                            rgb(0x7b8792)
                        },
                        coat(0.018)(x, q),
                        coat(0.022)(x, q),
                        0.016,
                        8.,
                        0.016,
                        true,
                    );
                }
            }
        }
    }
    let w = rim(top);
    m.patch(
        PAINT,
        MASK,
        &(|u: f64, v: f64| {
            let x = mix(-w, w, u);
            S(x, mix(top, cap(x), v))
        }),
        36.,
        3.,
    );
    m.patch(
        PAINT,
        SKY,
        &(|u: f64, v: f64| {
            let x = js::sin((u - 0.5) * js::PI) * h;
            let y = cap(x);
            [x, y, mix(S(x, y)[2], g.front, v)]
        }),
        42.,
        1.,
    );
    m.patch(
        TRIM,
        rgb(0x38414b),
        &(|u: f64, v: f64| {
            let x = mix(-h, h, u);
            [x, base, mix(S(x, base)[2], g.front, v)]
        }),
        28.,
        1.,
    );
    for y in [low - 0.038, high + 0.036] {
        row(y, y + 0.016, &(|q: f64| rim(q) - 0.01), rgb(0x4c555e), TRIM, 0.004, 1.);
    }
    row(high + 0.108, top + 0.073, &(|y: f64| 1.04 - 0.187 * js::pow((y - high - 0.108) / 0.354, 3.)), SEAL, RUBBER, 0.007, 4.);
    // Negative width keeps the text readable looking towards +Z.
    m.sticker(INK, PLACARD.service, &coat(0.015), 0.547, b + 2.241, -0.423, 0.211);
    m.sticker(INK, PLACARD.destination, &coat(0.015), -0.213, b + 2.241, -1.03, 0.221);
    m.sticker(GLYPH, if rear { PLACARD.tail_number } else { PLACARD.number }, &coat(0.013), 0., b + 0.399, if rear { -0.713 } else { -0.537 }, 0.181);
    let pivot = coat(0.027)(0.071, low - 0.134);
    m.rod(TRIM, rgb(0x252d31), coat(0.)(0.071, low - 0.134), pivot, 0.049, 14., 0.049, true);
    let blade = |t: f64| coat(0.028)(0.049 - 1.097 * t, low - 0.118 + t * 1.075);
    m.wiper(pivot, [blade(0.37), blade(0.982)], || {
        m.rod(RUBBER, SEAL, pivot, blade(0.658), 0.018, 7., 0.013, true);
        m.tube(RUBBER, SEAL, &js::range(0., 10.).map(|i| blade(0.37 + i * 0.068)).collect::<Vec<_>>(), 0.012, 6., false);
        if m.detailed {
            m.rod(TRIM, rgb(0x394149), pivot, blade(0.48), 0.01, 6., 0.01, true);
            m.rod(RUBBER, SEAL, blade(0.59), blade(0.74), 0.021, 6., 0.021, true);
        }
    });
    if m.detailed {
        m.housing(RUBBER, rgb(0x1a222a), coat(0.006)(0., high - 0.012), [0.172, 0.126, 0.059], 0.027, 'z', 4.);
    }
}
