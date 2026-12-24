//! src/scene/stations/houses-plaza.ts
use super::house_parts::*;
use super::name_band::arch_letters;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::signs::Signs;

// Station buildings that face a square or a wide road: Byeollae, Toegyewon,
// Pyeongnae-Hopyeong and Cheongpyeong on the Gyeongchun Line, and Yangjeong,
// Wondeok, Digital Media City and Korea Aerospace University on the
// Gyeongui-Jungang Line. Fronts follow the photographs in
// docs/seoul-station-survey.md. Widths and heights are read off doors, so
// they are estimates, as are the depths and the ends.
const BLUE: u32 = 0x2357a5;
const DARK: u32 = 0x24303a;
/// Part of an upright drum, its angles running from the square towards +u.
#[allow(clippy::too_many_arguments)]
pub fn drum(s: &impl Plan, cu: f64, cv: f64, r: f64, from: f64, to: f64, lo: f64, hi: f64, n: f64, color: &dyn Fn(f64) -> u32, w: f64) {
    let p = |k: f64, q: f64, y: f64| {
        let t = from + (to - from) * k / n;
        [cu + q * js::sin(t), cv + q * js::cos(t), y]
    };
    for k in js::range(0., n) {
        s.quad(color(k), &[p(k, r, lo), p(k + 1., r, lo), p(k + 1., w, hi), p(k, w, hi)]);
    }
}
pub fn doors(s: &Site, u: f64, v: f64, along: f64, high: f64, leaves: f64) {
    s.box_(Mat::RUBBER, u, v, high / 2., along, 0.1, high, DARK);
    for i in js::range_to(0., leaves) {
        s.box_(
            Mat::STEEL,
            u - along / 2. + along * i / leaves,
            v + 0.1,
            high / 2.,
            0.09,
            0.1,
            high,
            0xb9c0c2,
        );
    }
    s.box_(Mat::STEEL, u, v + 0.1, 2.2, along, 0.09, 0.08, 0xb9c0c2);
}
/// Byeollae: a long hall whose turquoise roof folds down to the road.
pub fn byeollae(s: &Site, labels: &Signs) {
    let half = 62.;
    let teal = 0x74b9b1;
    let panel = 0xcfd2d1;
    let front = 7.;
    s.box_(Mat::BASE, 0., -1., 5.4, 2. * half, 15., 12., panel);
    joints(s, 0., front - 0.48, 2. * half, 3.7, 7.8, 1.3);
    s.box_(Mat::PAINT, 0., front - 0.46, 1.7, 2. * half - 2., 0.1, 3.4, 0x35536b);
    for u in js::upto(-half + 2., half, 2.2) {
        s.box_(Mat::STEEL, u, front - 0.38, 1.7, 0.08, 0.1, 3.4, 0x9fb0b8);
    }
    // Clerestory under the eaves, then the leaning roof.
    s.box_(Mat::PAINT, 0., front - 0.46, 9.5, 2. * half - 1., 0.1, 2.9, 0x3b464b);
    for u in js::upto(-half + 1., half, 1.9) {
        s.box_(Mat::STEEL, u, front - 0.36, 9.5, 0.16, 0.14, 2.9, 0xbfc3c2);
    }
    s.quad(
        teal,
        &[[-half, front + 0.5, 11.], [half, front + 0.5, 11.], [half, -6., 14.2], [-half, -6., 14.2]],
    );
    s.quad(0x5f9d96, &[[-half, -8.4, 11.], [half, -8.4, 11.], [half, -6., 14.2], [-half, -6., 14.2]]);
    s.box_(Mat::PAINT, 0., front + 0.4, 11., 2. * half, 0.3, 0.35, 0xd9dddc);
    for u in js::through(-half, half, 3.1) {
        s.rod([u, front + 0.5, 11.05], [u, -6., 14.25], 0.04, 0x5fa39b);
    }
    // Slanting folds of the roof between the window bays.
    for (u, w) in [(26., 13.), (52., 9.)] {
        s.quad(
            teal,
            &[
                [u + 3., front + 0.2, 0.],
                [u + 8., front + 0.2, 0.],
                [u + w, front + 0.6, 11.],
                [u - 3., front + 0.6, 11.],
            ],
        );
    }
    // The white slab that carries the name leans across the bays.
    let lean = |y: f64| -15. - 1.35 * (11.6 - y);
    let out = |y: f64| front + 2.6 - 0.12 * y;
    s.quad(
        0xe2ebea,
        &[
            [lean(0.), out(0.), 0.],
            [-half - 1., out(0.), 0.],
            [-half - 1., out(8.), 8.],
            [lean(8.), out(8.), 8.],
        ],
    );
    s.quad(
        0xe4dcb4,
        &[
            [lean(8.), out(8.), 8.],
            [-half - 1., out(8.), 8.],
            [-half - 1., out(12.6), 12.6],
            [lean(12.6), out(12.6), 12.6],
        ],
    );
    s.quad(
        0xb4bbba,
        &[
            [lean(0.), out(0.), 0.],
            [lean(12.6), out(12.6), 12.6],
            [lean(12.6), front - 0.5, 12.6],
            [lean(0.), front - 0.5, 0.],
        ],
    );
    s.quad(
        teal,
        &[
            [lean(12.6), out(12.6), 12.6],
            [-half - 1., out(12.6), 12.6],
            [-half - 1., -6., 14.2],
            [lean(12.6), -6., 14.2],
        ],
    );
    let mut u = -34.;
    while u > -half {
        s.rod([u, out(0.) + 0.03, 0.], [u, out(8.) + 0.03, 8.], 0.025, 0xbcc9c8);
        u -= 1.5;
    }
    // Folded porch on slanting posts.
    s.quad(
        0xe7e8e5,
        &[[-9., front, 4.4], [10., front, 5.2], [12., front + 7., 6.1], [-11., front + 7., 5.]],
    );
    s.quad(
        0xb9bbb8,
        &[[-9., front, 4.1], [10., front, 4.9], [12., front + 7., 5.7], [-11., front + 7., 4.6]],
    );
    s.quad(
        0xf0f1ee,
        &[
            [-11., front + 7., 4.6],
            [12., front + 7., 5.7],
            [12., front + 7., 6.1],
            [-11., front + 7., 5.],
        ],
    );
    for u in [-7., -6., 8., 9.] {
        s.rod([u * 0.9, front + 5., -0.4], [u, front + 6., 5.], 0.13, 0xdfe2e1);
    }
    s.band(0., front + 1.4, 3.75, 11., 0.16, 0.6, BLUE);
    doors(s, 0., front - 0.3, 13., 3.3, 8.);
    // Covered escalator down from the walkway over the road.
    let grey = 0x8a8c8d;
    s.box_(Mat::BASE, 31., front + 4.6, 7.6, 8., 4., 5., grey);
    s.box_(Mat::BASE, 33., front + 4.6, 2.4, 1.2, 1.2, 5.6, grey);
    for v in [front + 2.6, front + 6.6] {
        s.quad(grey, &[[27., v, 5.1], [27., v, 10.1], [13., v, 3.2], [13., v, -0.4]]);
        s.quad(
            0x6f8b8b,
            &[[26.4, v + 0.03, 7.3], [26.4, v + 0.03, 9.], [14., v + 0.03, 2.9], [14., v + 0.03, 1.4]],
        );
    }
    s.quad(
        0x9a9c9d,
        &[
            [27., front + 2.6, 10.1],
            [27., front + 6.6, 10.1],
            [13., front + 6.6, 3.2],
            [13., front + 2.6, 3.2],
        ],
    );
    s.sign(labels.exterior, -34., out(10.3) + 0.2, 10.3, 20., 4.);
}
/// Toegyewon: a deep canopy on flared columns under a second, wider roof.
pub fn toegyewon(s: &Site, labels: &Signs) {
    let front = 5.5;
    let cream = 0xddd8cc;
    s.box_(Mat::BASE, 0., -0.4, 3.6, 86., 11.6, 8.4, cream);
    joints(s, 0., front - 0.08, 86., 0.4, 7.6, 1.);
    s.box_(Mat::PAINT, 0., front - 0.06, 6.1, 86., 0.08, 0.24, 0xc9c489);
    // Upper floor behind green lattice, and the long thin roof.
    s.box_(Mat::PAINT, 0., -1.4, 9.4, 84., 8.6, 3.4, 0x47514d);
    for u in js::upto(-41., 41., 4.1) {
        for k in [0., 1.] {
            s.rod([u + 4.1 * k, front - 2.4, 7.9], [u + 4.1 * (1. - k), front - 1.6, 11.], 0.09, 0x8fa58c);
        }
    }
    s.box_(Mat::BASE, 0., 0., 11.3, 46., 18., 0.5, 0xeceae4);
    s.rod([-23., 9., 11.3], [23., 9., 11.3], 0.28, 0xf0eee8);
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * 32.5, -1., 11., 19., 13., 0.35, 0x9fb39d);
    }
    for u in [-17., 17.] {
        s.rod([u, 2., 11.5], [u, 2., 14.4], 0.35, 0xa3aa9c);
    }
    // Canopy over the square.
    s.box_(Mat::BASE, 0., front + 5.6, 7.1, 38., 11.4, 1.1, 0xe9e6df);
    s.box_(Mat::BASE, 0., front + 5.6, 6.5, 37., 10.8, 0.14, 0xc9c6c0);
    for u in [-11.5, 11.5] {
        s.rod([u, front + 7., -0.5], [u, front + 7., 5.], 0.62, 0xbdb5a8);
        drum(s, u, front + 7., 0.64, -PI, PI, 4.6, 6.4, 14., &|_| 0xb1aa9e, 2.2);
    }
    for u in [-14., -8.4, -2.8, 2.8, 8.4, 14.] {
        s.rod([u, front + 0.5, -0.5], [u, front + 0.5, 6.4], 0.78, 0xcdc6b8);
    }
    for u in [-11.2, -5.6, 0., 5.6, 11.2] {
        doors(s, u, front + 0.1, 3.8, 3.4, 2.);
    }
    s.band(0., front + 0.9, 3.9, 7., 0.16, 0.55, BLUE);
    for u in js::upto(-15., 16., 5.) {
        for v in [front + 3., front + 7.5] {
            s.box_(Mat::LIGHT, u, v, 6.4, 0.34, 0.34, 0.05, 0xf4f1e6);
        }
    }
    // Slatted frame for the name, over the upper roof.
    for i in js::range(0., 10.) {
        s.box_(Mat::STEEL, 0., 7.4, 11.9 + 0.34 * i, 12.6, 0.05, 0.09, 0xc4c7c6);
    }
    for u in [-6., -2., 2., 6.] {
        s.rod([u, 7.3, 11.5], [u, 7.3, 15.], 0.06, 0xa5a9a9);
    }
    // Lamp columns lining the approach.
    for i in js::range(0., 4.) {
        for o in [-1., 1.] {
            s.box_(Mat::STEEL, o * 8.5, front + 15. + 5. * i, 1.7, 0.42, 0.42, 4., 0x8c8f92);
            s.box_(Mat::LIGHT, o * 8.5, front + 15.22 + 5. * i, 2., 0.24, 0.03, 2.4, 0xe9ecee);
        }
    }
    s.box_(Mat::BASE, 0., 7.4, 14.4, 9.2, 0.12, 3.5, 0xc2cad3);
    s.sign(labels.exterior, 0., 7.6, 14.4, 18., 3.6);
}
/// Pyeongnae-Hopyeong: a blank white block over broad steps.
pub fn pyeongnae(s: &Site, labels: &Signs) {
    let front = 7.;
    let floor = 1.95;
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * 36., -1., 5.9, 46., 14., 13., 0xdcdeda);
        joints(s, o * 36., front - 0.98, 46., 0.2, 9., 1.1);
        s.box_(Mat::PAINT, o * 36., front - 0.96, 10.3, 45., 0.08, 1.9, 0x5b6a70);
        for i in js::range_to(0., 20.) {
            s.box_(Mat::STEEL, o * 36. - 22.5 + 2.25 * i, front - 0.88, 10.3, 0.1, 0.1, 1.9, 0xd5d9d8);
        }
        s.box_(Mat::BASE, o * 36., -1., 12.5, 46.6, 14.8, 0.5, 0xeceeeb);
    }
    s.box_(Mat::BASE, 0., 0., 7.2, 26., 2. * front, 15.6, 0xeff0ec);
    joints(s, 0., front + 0.02, 26., 5.4, 14.6, 0.8);
    for u in js::through(-12., 12., 1.6) {
        s.box_(Mat::BASE, u, front + 0.02, 10., 0.03, 0.03, 9.2, 0xc4c8c7);
    }
    s.box_(Mat::BASE, 0., 0., 15.15, 26.6, 14.6, 0.3, 0xd9dcda);
    // Entrance at the head of the steps.
    s.box_(Mat::RUBBER, 0., front + 0.04, floor + 2., 15., 0.1, 4., 0x3a4146);
    for u in [-5., 0., 5.] {
        s.box_(Mat::STEEL, u, front + 0.16, floor + 1.6, 0.12, 0.12, 3.2, 0xc3c9ca);
    }
    for i in js::range_to(0., 10.) {
        s.box_(Mat::STEEL, -7.4 + 1.48 * i, front + 0.14, floor + 1.5, 0.06, 0.08, 3., 0x99a2a6);
    }
    s.band(0., front + 1.1, floor + 3.3, 15.6, 2., 0.72, BLUE);
    s.track_band(0., front + 0.3, floor + 2.4, 5.6, 0.12, 0.44, BLUE);
    s.box_(Mat::BASE, 0., front + 1.8, floor / 2. - 0.3, 25., 3.6, floor + 0.6, 0xbfb8a9);
    for i in js::range(0., 12.) {
        s.box_(
            Mat::BASE,
            0.,
            front + 3.75 + 0.34 * i,
            (floor - 0.16 * i) / 2. - 0.4,
            21.,
            0.36,
            floor - 0.16 * i + 0.8,
            if i % 2. != 0. { 0xb9b1a2 } else { 0xc9c2b4 },
        );
    }
    for o in [-1., 1.] {
        s.quad(
            0xe1ddd2,
            &[
                [o * 10.7, front + 3.6, floor + 0.9],
                [o * 10.7, front + 7.8, 0.75],
                [o * 10.7, front + 7.8, -0.5],
                [o * 10.7, front + 3.6, -0.5],
            ],
        );
        s.rod([o * 10.7, front + 3.6, floor + 0.9], [o * 10.7, front + 7.8, 0.75], 0.22, 0xeae6db);
        s.box_(Mat::BASE, o * 15.5, front + 9.4, 0.42, 4., 0.5, 0.12, 0x7a5b43);
        for k in [-1.4, 1.4] {
            s.box_(Mat::BASE, o * 15.5 + k, front + 9.4, 0.1, 0.3, 0.45, 0.6, 0x9b9a96);
        }
    }
    // Flower tubs down the middle of the square.
    for i in js::range(0., 4.) {
        drum(s, 0., front + 10.5 + 2.6 * i, 0.5, -PI, PI, -0.1, 0.62, 10., &|_| 0x8b6a4d, 0.85);
        s.box_(
            Mat::BASE,
            0.,
            front + 10.5 + 2.6 * i,
            0.72,
            1.2,
            1.2,
            0.36,
            if i % 2. != 0. { 0xd6a72c } else { 0xc4573a },
        );
    }
    s.box_(Mat::BASE, 0., front - 1., 16.5, 5.6, 0.5, 2.3, 0x9aa9b4);
    s.sign(labels.exterior, 0., front - 0.72, 16.55, 9.4, 1.88);
}
/// Cheongpyeong: a panelled drum with a balcony cut into it.
pub fn cheongpyeong(s: &Site, labels: &Signs) {
    let r = 12.;
    let top = 10.2;
    let n = 30.;
    let a = -PI * 0.58;
    let z = PI * 0.58;
    let wall = 0xdde1e4;
    // Seen from the square, +u lies to the left.
    let step = (z - a) / n;
    let at = |k: f64| a + step * (k + 0.5);
    let balcony = |k: f64| at(k) > -0.05 && at(k) < 0.62;
    let glass = |k: f64| at(k) > -1.02 && at(k) < -0.58;
    drum(s, 0., 0., r, a, z, 3.6, 5.2, n, &|k| if glass(k) { 0x5f858b } else { wall }, r);
    drum(
        s,
        0.,
        0.,
        r,
        a,
        z,
        7.7,
        top,
        n,
        &|k| if glass(k) && at(k) < -0.7 { 0x5f858b } else { wall },
        r,
    );
    drum(
        s,
        0.,
        0.,
        r - 0.02,
        a,
        z,
        -0.6,
        3.6,
        n,
        &|k| {
            if glass(k) {
                0x5f858b
            } else if at(k) > -0.32 && at(k) < 0.75 {
                0x3a464b
            } else {
                wall
            }
        },
        r - 0.02,
    );
    for k in js::range(0., n) {
        let t = a + step * k;
        let w = t + step;
        let p = |q: f64, x: f64, y: f64| [q * js::sin(x), q * js::cos(x), y];
        let inner = if balcony(k) { r - 2. } else { r };
        s.quad(
            if balcony(k) {
                0x4b5459
            } else if glass(k) {
                0x5f858b
            } else {
                wall
            },
            &[p(inner, t, 5.2), p(inner, w, 5.2), p(inner, w, 7.7), p(inner, t, 7.7)],
        );
        if balcony(k) {
            s.quad(0xc7cbcd, &[p(r - 2., t, 5.2), p(r - 2., w, 5.2), p(r, w, 5.2), p(r, t, 5.2)]);
            s.quad(0x9da2a5, &[p(r - 2., t, 7.7), p(r - 2., w, 7.7), p(r, w, 7.7), p(r, t, 7.7)]);
            for y in [5.65, 6.05, 6.3] {
                s.rod(p(r - 0.05, t, y), p(r - 0.05, w, y), 0.03, 0xe4e8e9);
            }
        }
        s.quad(0x9ea3a4, &[[0., 0., top], [0., 0., top], p(r, w, top), p(r, t, top)]);
        s.rod(p(r + 0.02, t, top + 0.06), p(r + 0.02, w, top + 0.06), 0.12, 0xc9ced1);
        for y in [1.1, 2.3, 4.4, 8.9] {
            if !glass(k) && !(y < 3. && at(k) > -0.32 && at(k) < 0.75) {
                s.rod(p(r + 0.01, t, y), p(r + 0.01, w, y), 0.018, 0xa9b0b4);
            }
        }
        if k % 2. == 0. && !balcony(k) {
            s.rod(p(r + 0.01, t, 3.7), p(r + 0.01, t, top), 0.018, 0xa9b0b4);
        }
        if at(k) > -0.12 && at(k) < 0.72 {
            s.quad(
                BLUE,
                &[p(r + 0.14, t, 3.7), p(r + 0.14, w, 3.7), p(r + 0.14, w, 4.4), p(r + 0.14, t, 4.4)],
            );
        }
    }
    // Two-storey wings, with the grey barrel of the platform hall behind.
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * 25., -3., 3., 28., 12., 7.2, 0xe0e2e3);
        joints(s, o * 25., 3.02, 28., 0.2, 6.3, 1.2);
        for i in js::range(0., 7.) {
            s.box_(Mat::PAINT, o * (14.5 + 3.4 * i), 3.04, 4.6, 1.7, 0.08, 1.2, 0x4c6168);
        }
        for k in js::range(0., 8.) {
            let f = |j: f64| {
                let t = PI * j / 8.;
                [-3.6 + 4.4 * js::cos(t), 6.6 + 3.4 * js::sin(t)]
            };
            let ([v, y], [w, h]) = (f(k), f(k + 1.));
            s.quad(
                if k % 2. != 0. { 0x9da3a7 } else { 0xa8aeb1 },
                &[[o * 11., v, y], [o * 39., v, y], [o * 39., w, h], [o * 11., w, h]],
            );
        }
    }
    s.box_(Mat::BASE, 0., -5., 4.6, 20., 8., 10.4, 0xd4d8da);
    // Letters stand on a light frame along the rim.
    for u in [-3.4, -1.2, 1., 3.2] {
        s.rod([u, 9.6, top], [u, 9.6, top + 2.6], 0.05, 0xb5babd);
    }
    // Farm shop beside the entrance.
    s.box_(Mat::BASE, -20., 8., 1.5, 6.4, 3.4, 3.6, 0x9b9ea0);
    s.box_(Mat::BASE, -20., 8.1, 3.5, 6.8, 3.9, 0.5, 0xd9d9d5);
    s.quad(0xb9bdbd, &[[-23., 9.7, 2.9], [-17., 9.7, 2.9], [-17., 11.2, 2.4], [-23., 11.2, 2.4]]);
    s.box_(Mat::PAINT, -20., 9.74, 1.5, 5.4, 0.08, 1.6, 0x3c6670);
    s.sign(labels.exterior, 0., 9.72, top + 2., 17., 3.4);
}
/// Yangjeong: a tiled wall with a mint glass wedge above a round arch.
pub fn yangjeong(s: &Site, labels: &Signs) {
    let half = 52.;
    let front = 6.;
    let tile = 0xd9d2c4;
    let mint = 0x9cc9bd;
    s.box_(Mat::BASE, 0., -1., 4.6, 2. * half, 13.9, 11.2, tile);
    joints(s, 0., front - 0.03, 2. * half, 0.3, 7.6, 0.95);
    for u in js::upto(-half + 1.9, half, 1.9) {
        s.box_(Mat::BASE, u, front - 0.03, 4., 0.03, 0.03, 7.4, 0xb8b1a4);
    }
    s.box_(Mat::PAINT, 0., front - 0.02, 8.6, 2. * half, 0.08, 1.3, 0x79999a);
    for u in js::through(-half, half, 1.6) {
        s.box_(Mat::STEEL, u, front + 0.05, 8.6, 0.08, 0.08, 1.3, 0xcfd4d1);
    }
    s.box_(Mat::BASE, 0., -0.9, 9.75, 2. * half + 0.4, 14.4, 0.95, 0xc9a987);
    // The wedge narrows towards the entrance.
    let wide = |y: f64| 7.4 + 1.75 * (y - 3.6);
    s.quad(
        mint,
        &[
            [-wide(3.6), front + 0.08, 3.6],
            [wide(3.6), front + 0.08, 3.6],
            [wide(8.1), front + 0.08, 8.1],
            [-wide(8.1), front + 0.08, 8.1],
        ],
    );
    for y in js::upto(4.2, 8.2, 0.78) {
        s.box_(Mat::STEEL, 0., front + 0.13, y, 2. * wide(y), 0.07, 0.09, 0x8d9a92);
    }
    for u in js::through(-14., 14., 1.15) {
        let lo = js::max(3.6, 3.6 + (js::abs(u) - 7.4) / 1.75);
        if lo < 8. {
            s.box_(Mat::STEEL, u, front + 0.13, (lo + 8.1) / 2., 0.09, 0.07, 8.1 - lo, 0x8d9a92);
        }
    }
    let n = 20.;
    let ring = |k: f64, q: f64, v: f64| {
        let t = PI * k / n;
        [q * js::cos(t), v, 2.7 + 0.62 * q * js::sin(t)]
    };
    for k in js::range(0., n) {
        s.quad(
            0xe6e1d6,
            &[
                ring(k, 5.9, front + 1.7),
                ring(k + 1., 5.9, front + 1.7),
                ring(k + 1., 7.5, front + 1.7),
                ring(k, 7.5, front + 1.7),
            ],
        );
        s.quad(
            0xd3cdc0,
            &[
                ring(k, 7.5, front + 1.7),
                ring(k + 1., 7.5, front + 1.7),
                ring(k + 1., 7.5, front),
                ring(k, 7.5, front),
            ],
        );
        s.quad(
            0xb7b1a5,
            &[
                ring(k, 5.9, front + 1.7),
                ring(k + 1., 5.9, front + 1.7),
                ring(k + 1., 5.9, front + 0.2),
                ring(k, 5.9, front + 0.2),
            ],
        );
        s.quad(
            0xcfc8ba,
            &[
                [0., front + 0.2, 2.7],
                [0., front + 0.2, 2.7],
                ring(k + 1., 5.9, front + 0.2),
                ring(k, 5.9, front + 0.2),
            ],
        );
    }
    doors(s, 0., front + 0.2, 12., 2.9, 8.);
    for u in [-6.9, 0., 6.9] {
        s.rod([u, front + 1.3, -0.5], [u, front + 1.3, if u != 0. { 2.8 } else { 5.4 }], 0.55, 0xe0dacd);
    }
    s.box_(Mat::PAINT, 0., front + 1.95, 3.05, 15.4, 0.14, 0.62, 0x3f78b4);
    for i in js::range(0., 2.) {
        s.box_(Mat::BASE, 0., front + 2.6 + 0.4 * i, 0.1 - 0.16 * i, 17., 0.9, 0.3, 0xb8b4ab);
    }
    // Clipped conifers either side of the steps.
    for o in [-1., 1.] {
        for i in js::range(0., 3.) {
            drum(
                s,
                o * (10. + 2.6 * i),
                front + 1.5,
                1.15,
                -PI,
                PI,
                -0.2,
                3. + 0.4 * (i % 2.),
                9.,
                &|k| if k % 2. != 0. { 0x35542f } else { 0x3e6037 },
                0.12,
            );
        }
    }
    s.box_(Mat::PAINT, 0., front - 0.6, 11.3, 5.4, 0.5, 2., 0x2f7f6d);
    s.sign(labels.exterior, 0., front - 0.3, 11.35, 8.6, 1.72);
}
/// Wondeok: low white wings beside a glazed hall under a folded roof.
pub fn wondeok(s: &Site, labels: &Signs) {
    let front = 6.;
    let post = 0x7f9aa6;
    for (u, along) in [(-18., 24.), (17.5, 17.)] {
        s.box_(Mat::BASE, u, -1.4, 2.2, along, 13.2, 5.6, 0xe4e5e3);
        joints(s, u, front - 0.78, along, 0.3, 4.8, 0.9);
        s.box_(Mat::BASE, u, -1.4, 5.1, along + 0.5, 13.8, 0.3, 0xb9bcba);
        let m = js::round(along / 4.4);
        for i in js::range(0., m) {
            s.box_(
                Mat::PAINT,
                u - along / 2. + along * (i + 0.5) / m,
                front - 0.76,
                2.,
                1.5,
                0.08,
                1.5,
                0x4e646e,
            );
        }
    }
    s.box_(Mat::BASE, 0., -1.6, 3.2, 14., 12.4, 7.6, 0xdadddc);
    glazed(s, -1., front - 0.9, 15., 0.1, 6.6, 1.5, 0x4e7f98);
    doors(s, -1., front - 0.7, 7., 2.6, 4.);
    s.band(-1., front - 0.55, 3.05, 7.6, 0.12, 0.55, BLUE);
    // Butterfly roof over the entrance, on forked posts.
    let roof = |o: f64, y: f64| {
        s.quad(
            0xd7dada,
            &[
                [4. + o, front - 6., 7.3 + y],
                [-12., front - 6., 8.5 + y],
                [-12., front + 6.4, 8.5 + y],
                [4. + o, front + 6.4, 7.3 + y],
            ],
        );
    };
    roof(0., 0.);
    roof(0., 0.34);
    s.quad(
        0xeceeed,
        &[
            [4., front + 6.4, 7.3],
            [-12., front + 6.4, 8.5],
            [-12., front + 6.4, 8.84],
            [4., front + 6.4, 7.64],
        ],
    );
    for u in [-10.5, 1.8] {
        for v in [front + 0.8, front + 5.] {
            let y = 7.3 + (4. - u) * 0.075;
            s.rod([u, v, -0.5], [u, v, y - 2.2], 0.2, post);
            for o in [-1., 1.] {
                s.rod([u, v, y - 2.2], [u + o * 1.5, v, y - 0.05], 0.13, post);
            }
        }
    }
    s.quad(
        0x5aa6cc,
        &[
            [-8.5, front - 0.6, 3.7],
            [6.5, front - 0.6, 3.7],
            [6.5, front + 2.4, 4.3],
            [-8.5, front + 2.4, 4.3],
        ],
    );
    for i in js::range(0., 9.) {
        s.box_(Mat::STEEL, -17., front - 3., 5.6 + 0.32 * i, 9., 0.05, 0.08, 0xc4c8c9);
    }
    for u in [-21., -18.3, -15.7, -13.] {
        s.rod([u, front - 3.1, 5.2], [u, front - 3.1, 8.4], 0.05, 0xa5abad);
    }
    s.sign(labels.exterior, -17., front - 2.94, 7.1, 8.4, 1.68);
}
/// Digital Media City: stepped stone wings about an arched glass bay.
pub fn media_city(s: &Site, _: &Signs) {
    let front = 12.;
    let back = -12.;
    let stone = 0xb9b2a4;
    let glass = 0x35505a;
    let deep = front - back;
    for (w, h, set) in [(21., 9.4, 1.5), (15., 12., 1.), (9.6, 14.6, 0.5), (6.3, 16.4, 0.)] {
        s.box_(Mat::BASE, 0., -set / 2., h / 2. - 0.4, 2. * w, deep - set, h + 0.8, stone);
        joints(s, 0., front - set + 0.02, 2. * w, 0.3, h, 0.82);
        s.box_(Mat::BASE, 0., -set / 2., h + 0.1, 2. * w + 0.3, deep - set + 0.3, 0.24, 0xcac4b7);
    }
    // Panes follow the steps of the parapet.
    for o in [-1., 1.] {
        for (u, along, lo, hi, v) in [
            (7.9, 2.4, 4.6, 12.4, front - 0.45),
            (12.3, 5., 4.6, 10., front - 0.95),
            (18., 4.6, 4.6, 7.6, front - 1.45),
        ] {
            s.box_(Mat::PAINT, o * u, v, (lo + hi) / 2., along, 0.12, hi - lo, glass);
            let n = js::round(along / 1.2);
            let m = js::round((hi - lo) / 1.);
            for i in js::range_to(0., n) {
                s.box_(
                    Mat::STEEL,
                    o * u - along / 2. + along * i / n,
                    v + 0.08,
                    (lo + hi) / 2.,
                    0.06,
                    0.08,
                    hi - lo,
                    0x7e8f94,
                );
            }
            for i in js::range_to(0., m) {
                s.box_(Mat::STEEL, o * u, v + 0.08, lo + (hi - lo) * i / m, along, 0.08, 0.06, 0x7e8f94);
            }
        }
        s.box_(Mat::PAINT, o * 4.9, front + 0.04, 6.6, 1.15, 0.1, 10.6, glass);
        for y in js::range(1.6, 12.) {
            s.box_(Mat::STEEL, o * 4.9, front + 0.1, y, 1.15, 0.06, 0.06, 0x7e8f94);
        }
        for k in js::range(0., 10.) {
            let p = |j: f64| [o * 4.9 + 0.55 * js::cos(PI * j / 5.), front + 0.07, 14.6 + 0.55 * js::sin(PI * j / 5.)];
            s.quad(0xe6e4de, &[[o * 4.9, front + 0.07, 14.6], [o * 4.9, front + 0.07, 14.6], p(k), p(k + 1.)]);
        }
    }
    s.box_(Mat::BASE, 0., front + 0.3, 7.6, 7.4, 0.8, 16.4, 0xaaa395);
    s.box_(Mat::PAINT, 0., front + 0.74, 8.4, 5.6, 0.1, 14., glass);
    for i in js::range_to(0., 5.) {
        s.box_(Mat::STEEL, -2.8 + 1.12 * i, front + 0.82, 8.4, 0.07, 0.08, 14., 0x7e8f94);
    }
    for y in js::upto(2., 15.4, 0.96) {
        s.box_(Mat::STEEL, 0., front + 0.82, y, 5.6, 0.08, 0.06, 0x7e8f94);
    }
    // Round head with its wheel of glazing bars and the rim for the letters.
    let n = 16.;
    let arc = |k: f64, q: f64, v: f64| [q * js::cos(PI * k / n), v, 15.4 + q * js::sin(PI * k / n)];
    for k in js::range(0., n) {
        s.quad(
            glass,
            &[
                [0., front + 0.76, 15.4],
                [0., front + 0.76, 15.4],
                arc(k, 2.8, front + 0.76),
                arc(k + 1., 2.8, front + 0.76),
            ],
        );
        s.quad(
            0x8a9396,
            &[
                arc(k, 2.8, front + 0.9),
                arc(k + 1., 2.8, front + 0.9),
                arc(k + 1., 4., front + 0.9),
                arc(k, 4., front + 0.9),
            ],
        );
        s.quad(
            0x9da5a7,
            &[
                arc(k, 4., front + 0.9),
                arc(k + 1., 4., front + 0.9),
                arc(k + 1., 4., front - 1.4),
                arc(k, 4., front - 1.4),
            ],
        );
        s.quad(
            0x838b8e,
            &[
                [0., front - 1.4, 15.4],
                [0., front - 1.4, 15.4],
                arc(k, 4., front - 1.4),
                arc(k + 1., 4., front - 1.4),
            ],
        );
        if k % 2. == 0. {
            s.rod([0., front + 0.82, 15.4], arc(k, 2.8, front + 0.82), 0.04, 0xc6ccce);
        }
        s.rod(arc(k, 1.4, front + 0.82), arc(k + 1., 1.4, front + 0.82), 0.04, 0xc6ccce);
    }
    // Porch with a dark fascia.
    s.box_(Mat::PAINT, 0., front + 2.2, 3.7, 12.4, 4., 0.9, 0x4d5356);
    s.band(0., front + 4.24, 3.7, 8.8, 0.1, 0.62, BLUE);
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * 5.8, front + 2.2, 1.4, 0.6, 3.4, 3.8, stone);
    }
    doors(s, 0., front + 0.95, 9.6, 3.1, 6.);
    s.box_(Mat::BASE, 0., front + 3., -0.1, 14., 5.6, 0.4, 0xc3bfb5);
    s.box_(Mat::PAINT, 19., front - 1.2, 1.2, 2.6, 0.1, 2.4, 0xe7e6df);
    // Half a disc of eight metres over the arch.
    s.sign(arch_letters(s), 0., front + 0.93, 17.4, 8., 4.);
}
/// Korea Aerospace University: orange bands around a bowed glass front.
pub fn aerospace(s: &Site, labels: &Signs) {
    let front = 9.;
    let half = 24.5;
    let panel = 0xc9cac8;
    let orange = 0xc98536;
    s.box_(Mat::BASE, 0., -1., 3.9, 2. * half, 2. * front - 2., 9.2, panel);
    joints(s, 0., front - 1.98, 2. * half, 0.4, 8.3, 1.05);
    s.box_(Mat::BASE, 0., -1., 8.6, 2. * half + 0.3, 2. * front - 1.7, 0.26, 0xdadbd8);
    let v = front - 1.96;
    for u in [-20.5, -16.5, 14., 18.5, 22.] {
        for (y, h) in [(1.7, 1.9), (5.9, 1.5)] {
            s.box_(Mat::PAINT, u, v, y, 2.5, 0.08, h, 0x4d6872);
            for k in [-1.25, 0., 1.25] {
                s.box_(Mat::STEEL, u + k, v + 0.07, y, 0.07, 0.07, h, 0xe0e3e2);
            }
            if y < 3. {
                for k in js::upto(-1.1, 1.2, 0.22) {
                    s.box_(Mat::STEEL, u + k, v + 0.16, y, 0.03, 0.03, h + 0.2, 0xc3c6c5);
                }
            }
        }
    }
    // The bow is a shallow arc struck from a centre behind the wall.
    let r = 17.;
    let cv = v - r + 3.1;
    let a = 0.6;
    let n = 16.;
    drum(
        s,
        -2.,
        cv,
        r,
        -a,
        a,
        -0.4,
        3.5,
        n,
        &|k| if k > 4. && k < 11. { 0x2e3a40 } else { panel },
        r,
    );
    drum(s, -2., cv, r, -a, a, 4.7, 7.6, n, &|_| 0x5d8386, r);
    let p = |t: f64, q: f64, y: f64| [-2. + q * js::sin(t), cv + q * js::cos(t), y];
    for k in js::range_to(0., n) {
        s.rod(
            p(-a + 2. * a * k / n, r + 0.04, 4.7),
            p(-a + 2. * a * k / n, r + 0.04, 7.6),
            0.045,
            0xe3e7e5,
        );
    }
    for y in [5.7, 6.65] {
        for k in js::range(0., n) {
            s.rod(
                p(-a + 2. * a * k / n, r + 0.04, y),
                p(-a + 2. * a * (k + 1.) / n, r + 0.04, y),
                0.04,
                0xe3e7e5,
            );
        }
    }
    for (lo, hi, q, e) in [(3.5, 4.7, r + 1.5, 0.68), (7.6, 9.1, r + 0.8, 0.6)] {
        drum(s, -2., cv, q, -e, e, lo, hi, n, &|_| orange, q);
        for k in js::range(0., n) {
            let t = -e + 2. * e * k / n;
            let w = -e + 2. * e * (k + 1.) / n;
            s.quad(0xd8d3c8, &[p(t, q, lo), p(w, q, lo), p(w, r - 4., lo), p(t, r - 4., lo)]);
            s.quad(0xd3d4d1, &[p(t, q, hi), p(w, q, hi), p(w, r - 4., hi), p(t, r - 4., hi)]);
        }
    }
    for u in [-5., 1.] {
        s.band(u, cv + r + 0.2, 3.05, 4.4, 0.14, 0.56, BLUE);
    }
    // Half-round board for the name on the roof line.
    for k in js::range(0., 12.) {
        let f = |j: f64| [-2. + 3.6 * js::cos(PI * j / 12.), v + 1.6, 8.9 + 2.5 * js::sin(PI * j / 12.)];
        s.quad(0xaab4bd, &[[-2., v + 1.6, 8.9], [-2., v + 1.6, 8.9], f(k), f(k + 1.)]);
    }
    for i in js::range(0., 3.) {
        s.box_(Mat::BASE, -2., front + 1.6 + 0.4 * i, 0.3 - 0.16 * i, 30., 2.2, 0.4, 0xbdbab2);
    }
    s.box_(Mat::BASE, 0., -1., 0.1, 2. * half + 0.1, 2. * front - 1.9, 0.9, 0xaeb0ae);
    s.box_(Mat::BASE, half - 3., -1., 4.2, 6.1, 2. * front - 1.4, 9.2, PALE);
    s.sign(labels.exterior, -2., v + 1.75, 9.8, 6., 1.2);
    s.box_(Mat::BASE, -half + 0.4, front - 1.9, 3.9, 0.9, 0.5, 9., WHITE);
}
