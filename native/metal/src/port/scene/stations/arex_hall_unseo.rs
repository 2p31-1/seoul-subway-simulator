//! src/scene/stations/arex-hall-unseo.ts
use super::arex_hall_parts::{bar, front, ground, mass, panel, pillar, sheet, title};
use super::arex_parts::Shed;
use super::arex_unseo::unseo_height;
use crate::js;
use crate::material::Mat;

// Unseo headhouse, on the town side. A ribbed silver roof falls from the shed
// to two low points on the plaza and leaves an arched front between them.
// The 2010 aerial view and front photos give the shape. Sizes are estimates
// fitted to the building outline and exit 1 of OpenStreetMap.
const REACH: f64 = 31.;
const SILVER: u32 = 0xb9bfc3;
fn edge(t: f64) -> f64 {
    25. + 12.5 * js::pow(t / REACH, 2.)
}
pub fn unseo_hall(s: &Shed, hi: f64) {
    // The roof leaves the shed near its skylight, not at the wall: photo 42749.
    let eave = hi + 0.1;
    let y0 = ground(s, 0., 33.);
    let from = eave - 3.4;
    let peak = unseo_height(s, from) + 0.16;
    let crest = |q: f64| peak - (peak - y0 - 0.7) * js::pow((q - from) / (37.5 - from), 1.5);
    let roof = |t: f64, u: f64| {
        let q = from + (edge(t) - from) * u;
        [t * (0.8 + 0.2 * u), q, crest(q)]
    };
    let n = 20.;
    let m = 7.;
    sheet(s, Mat::BASE, n, m, |i, j| roof(-REACH + 2. * REACH * i / n, j / m), SILVER);
    for i in js::range_to(0., 2. * n) {
        let t = -REACH + REACH * i / n;
        for j in js::range(0., m) {
            let a = roof(t, j / m);
            let b = roof(t, (j + 1.) / m);
            bar(s, [a[0], a[1], a[2] + 0.04], [b[0], b[1], b[2] + 0.04], 0.035, 0x9ba3a8);
        }
    }
    // Deep white rim along the arch and down both flanks.
    for i in js::range(0., n) {
        let a = roof(-REACH + 2. * REACH * i / n, 1.);
        let b = roof(-REACH + 2. * REACH * (i + 1.) / n, 1.);
        panel(s, Mat::BASE, a, b, [b[0], b[1], b[2] - 0.55], [a[0], a[1], a[2] - 0.55], 0xd7dadb);
    }
    for k in [-1., 1.] {
        for j in js::range(0., m) {
            let a = roof(k * REACH, j / m);
            let b = roof(k * REACH, (j + 1.) / m);
            let foot = |p: [f64; 3]| if p[1] > hi { y0 } else { js::min(p[2], unseo_height(s, p[1])) };
            panel(s, Mat::GLASS, a, b, [b[0], b[1], foot(b)], [a[0], a[1], foot(a)], 0x7fa9a4);
            panel(s, Mat::BASE, a, b, [b[0], b[1], b[2] - 0.4], [a[0], a[1], a[2] - 0.4], 0xd7dadb);
        }
    }
    // Green-tinted clerestory under the arch, louvred across.
    let wall = 24.4;
    let wide = 20.;
    for i in (0..10).map(f64::from) {
        let t = -wide + i * wide / 5.;
        let q = t + wide / 5.;
        let top = |at: f64| crest(wall) - 0.1 - 0.012 * js::abs(at);
        panel(s, Mat::GLASS, [t, wall, y0 + 3.9], [q, wall, y0 + 3.9], [q, wall, top(q)], [t, wall, top(t)], 0x6f9c98);
        for y in js::upto(y0 + 4.6, top(t) - 0.2, 0.7) {
            mass(s, Mat::PAINT, t + wide / 10., wall + 0.06, y, 0.12, 0.07, wide / 5., 0xc6ced0);
        }
        mass(s, Mat::PAINT, t, wall, (y0 + 3.9 + top(t)) / 2., 0.12, top(t) - y0 - 3.9, 0.08, 0xc6ced0);
    }
    // Low entrance hall with its own curved roof.
    let face = 33.4;
    sheet(
        s,
        Mat::BASE,
        10.,
        3.,
        |i, j| {
            let t = -18. + 36. * i / 10.;
            [t, wall + (face + 1.5 - wall) * j / 3., y0 + 4.55 - 0.65 * j / 3. - 0.7 * js::pow(t / 18., 2.)]
        },
        0xc3c9cb,
    );
    for i in (0..10).map(f64::from) {
        let t = -18. + 3.6 * i;
        let y = |at: f64| y0 + 3.9 - 0.7 * js::pow(at / 18., 2.);
        panel(
            s,
            Mat::BASE,
            [t, face + 1.5, y(t)],
            [t + 3.6, face + 1.5, y(t + 3.6)],
            [t + 3.6, face + 1.5, y(t + 3.6) - 0.42],
            [t, face + 1.5, y(t) - 0.42],
            0xe1e3e3,
        );
    }
    front(s, -15.6, 15.6, face, y0, y0 + 3.05, 1.3, 0x5f7f80, 0x737b7e);
    for k in [-1., 1.] {
        panel(s, Mat::GLASS, [k * 15.6, wall, y0], [k * 15.6, face, y0], [k * 15.6, face, y0 + 3.05], [k * 15.6, wall, y0 + 3.9], 0x5f7f80);
        for t in [4.4, 12.8] {
            pillar(s, Mat::PAINT, k * t, face + 1., y0, y0 + 3.4, 0.24, 0xe0e1de);
        }
    }
    mass(s, Mat::GRANITE, 0., (wall + face) / 2. + 1.6, y0 - 0.2, face - wall + 3.4, 0.44, 34., 0xb8b8b2);
    // The name stands on the roof, right of the arch: photos 20268 and 46911.
    let at = 28.2;
    title(s, 20.6, at, crest(at) + 1.55, 8., 1.);
    for t in [16.9, 19.4, 21.8, 24.3] {
        bar(s, [t, at - 0.06, crest(at) - 0.1], [t, at - 0.06, crest(at) + 2.3], 0.04, 0x3d4a58);
        bar(s, [t, at - 1.3, crest(at - 1.3)], [t, at - 0.06, crest(at) + 1.9], 0.03, 0x3d4a58);
    }
    for h in [0.7, 2.35] {
        bar(s, [16.5, at - 0.06, crest(at) + h], [24.7, at - 0.06, crest(at) + h], 0.035, 0x3d4a58);
    }
}
