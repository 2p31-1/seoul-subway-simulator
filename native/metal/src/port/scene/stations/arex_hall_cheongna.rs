//! src/scene/stations/arex-hall-cheongna.ts
use super::arex_hall_parts::{bar, front, ground, mass, panel, pillar, title};
use super::arex_parts::{Shed, across, along};
use crate::js;
use crate::material::Mat;
use crate::scene::open_station::Apron;

// Cheongna International City. A long passage with moving walkways crosses
// Gyeongmyeong-daero to a glass wedge on the far side. Its silver roof starts
// at a raking prow and falls to a covered walk. The outline follows two
// front photographs; it is set behind the footway OSM 932904664 and the
// height is adapted to the raised track of the game.
const SILVER: u32 = 0xc9cccb;
const GLASS: u32 = 0x4f8580;
const FRAME: u32 = 0x9fb1b0;
const FLOOR: f64 = 7.62;
const TOP: f64 = 11.2;
const RIDGE: [[f64; 2]; 5] = [[-46., 13.6], [-22., 13.4], [8., 8.3], [27., 3.6], [46., -0.6]];
fn roof(t: f64) -> f64 {
    let i = RIDGE.iter().position(|p| p[0] >= t).unwrap_or(1).max(1);
    let ([a, h], [b, k]) = (RIDGE[i - 1], RIDGE[i]);
    h + (k - h) * (t - a) / (b - a)
}
pub fn cheongna_hall(s: &Shed, lo: f64) {
    let Apron { left, right, .. } = s.aprons[0];
    let m = across(s, (left + right) / 2.);
    let shed = js::min(across(s, lo), across(s, s.gap - lo));
    let back = -83.;
    let face = -97.;
    let y0 = ground(s, 0., face);
    // Enclosed landing over the stairs, open towards the platform below.
    let a = -7.4;
    let knee = 2.4;
    let z = 19.;
    let w = 2.5;
    let low = |t: f64| {
        if t < knee { 4.9 + (FLOOR - 5.35) * js::max(0., (t + 1.5) / (knee + 1.5)) } else { FLOOR - 0.45 }
    };
    let high = |t: f64| {
        if t < knee { 5.2 + (TOP - 5.2) * (t - a) / (knee - a) } else { TOP }
    };
    let cuts = [a, -1.5, knee, 8.4, z];
    for i in js::range(1., cuts.len() as f64) {
        let t = cuts[(i - 1.) as usize];
        let u = cuts[i as usize];
        for k in [-1., 1.] {
            let q = m + k * w;
            if k < 0. && t == 8.4 {
                continue;
            }
            panel(s, Mat::BASE, [t, q, low(t)], [u, q, low(u)], [u, q, high(u)], [t, q, high(t)], 0xd9dcda);
            if t < knee {
                continue;
            }
            let n = js::max(1., js::round((u - t) / 2.6));
            for j in js::range(0., n) {
                let at = t + (j + 0.5) * (u - t) / n;
                mass(s, Mat::BASE, at, q, 9.45, 0.07, 1.5, 1.9, 0x5b777a);
                for o in [-0.97, 0., 0.97] {
                    mass(s, Mat::PAINT, at + o, q, 9.45, 0.11, 1.5, 0.07, 0xe8eae8);
                }
            }
        }
        panel(
            s,
            Mat::BASE,
            [t, m - w - 0.15, high(t)],
            [t, m + w + 0.15, high(t)],
            [u, m + w + 0.15, high(u)],
            [u, m - w - 0.15, high(u)],
            0x9da4a5,
        );
        panel(
            s,
            Mat::BASE,
            [t, m - w, high(t) - 0.12],
            [t, m + w, high(t) - 0.12],
            [u, m + w, high(u) - 0.12],
            [u, m - w, high(u) - 0.12],
            0xe8e8e2,
        );
        if t >= knee {
            mass(s, Mat::BASE, (t + u) / 2., m, FLOOR - 0.24, 2. * w, 0.42, u - t, 0xb4b6b3);
        }
    }
    panel(s, Mat::BASE, [z, m - w, FLOOR - 0.45], [z, m + w, FLOOR - 0.45], [z, m + w, TOP], [z, m - w, TOP], 0xd9dcda);
    // Passage across the southern track, with rounded cream window frames.
    let span = m - w - back;
    let centre = (m - w + back) / 2.;
    let wide = z - 8.4;
    let axis = (z + 8.4) / 2.;
    mass(s, Mat::CEMENT, axis, centre, FLOOR - 0.28, span, 0.5, wide, 0xb2b4b0);
    mass(s, Mat::BASE, axis, centre, TOP + 0.12, span, 0.3, wide + 0.5, 0xaab0b1);
    for t in [8.4, z] {
        panel(s, Mat::BASE, [t, m - w, FLOOR - 0.5], [t, back, FLOOR - 0.5], [t, back, FLOOR + 0.8], [t, m - w, FLOOR + 0.8], 0xe5e2d6);
        panel(s, Mat::BASE, [t, m - w, TOP - 0.7], [t, back, TOP - 0.7], [t, back, TOP], [t, m - w, TOP], 0xe5e2d6);
        panel(s, Mat::GLASS, [t, m - w, FLOOR + 0.8], [t, back, FLOOR + 0.8], [t, back, TOP - 0.7], [t, m - w, TOP - 0.7], 0x9db8b8);
        let n = js::max(2., js::round(span / 4.2));
        for i in js::range_to(0., n) {
            mass(s, Mat::BASE, t, m - w - span * i / n, FLOOR + 1.85, 0.7, 2.2, 0.16, 0xe5e2d6);
        }
    }
    for q in [shed - 4.4, shed - 24., -46.5, back + 1.4] {
        for t in [9.4, z - 1.] {
            pillar(s, Mat::PAINT, t, q, ground(s, t, q) - 0.4, FLOOR - 0.5, 0.4, 0xb9bab5);
        }
    }
    // Folded roof with a deep silver edge towards the plaza.
    for i in js::range(1., RIDGE.len() as f64) {
        let [t, h] = RIDGE[(i - 1.) as usize];
        let [u, k] = RIDGE[i as usize];
        let over = face - 2.2;
        panel(s, Mat::BASE, [t, over, h + 0.75], [t, back + 1.4, h + 0.75], [u, back + 1.4, k + 0.75], [u, over, k + 0.75], SILVER);
        panel(s, Mat::BASE, [t, over, h], [t, back + 1.4, h], [u, back + 1.4, k], [u, over, k], 0xd9dad5);
        for q in [over, back + 1.4] {
            panel(s, Mat::BASE, [t, q, h], [u, q, k], [u, q, k + 0.75], [t, q, h + 0.75], 0xdcddd8);
        }
        let n = js::round((u - t) / 1.4);
        for j in js::range(0., n) {
            let at = t + j * (u - t) / n;
            let y = roof(at) + 0.78;
            bar(s, [at, over, y], [at, back + 1.4, y], 0.03, 0xa3aaac);
        }
    }
    for [t, h] in [RIDGE[0], RIDGE[RIDGE.len() - 1]] {
        panel(s, Mat::BASE, [t, face - 2.2, h], [t, back + 1.4, h], [t, back + 1.4, h + 0.75], [t, face - 2.2, h + 0.75], 0xdcddd8);
    }
    // The glass leans out below the prow, so its foot starts further along.
    let foot = |y: f64| -20. - 21. * js::max(0., (y - y0) / (13.4 - y0));
    let edge = 27.;
    let low0 = y0 + 0.35;
    for q in [face, back] {
        let cuts = [-20., -8., 8., 18., edge];
        panel(s, Mat::GLASS, [foot(13.4), q, roof(foot(13.4))], [-20., q, low0], [-20., q, roof(-20.)], [-20., q, roof(-20.)], GLASS);
        for i in js::range(1., cuts.len() as f64) {
            panel(
                s,
                Mat::GLASS,
                [cuts[(i - 1.) as usize], q, low0],
                [cuts[i as usize], q, low0],
                [cuts[i as usize], q, roof(cuts[i as usize])],
                [cuts[(i - 1.) as usize], q, roof(cuts[(i - 1.) as usize])],
                GLASS,
            );
        }
        for t in js::through(-20., edge, 2.35) {
            mass(s, Mat::PAINT, t, q, (low0 + roof(t)) / 2., 0.1, roof(t) - low0, 0.08, FRAME);
        }
        for t in js::upto(-38., -20., 2.35) {
            let y = y0 + (-20. - t) / 21. * (13.4 - y0);
            if y < roof(t) {
                mass(s, Mat::PAINT, t, q, (y + roof(t)) / 2., 0.1, roof(t) - y, 0.08, FRAME);
            }
        }
        for y in js::upto(y0 + 2.4, 13., 2.2) {
            let mut u = edge;
            while u > foot(y) && roof(u) < y {
                u -= 0.5;
            }
            if u > foot(y) + 1. {
                mass(s, Mat::PAINT, (foot(y) + u) / 2., q, y, 0.1, 0.08, u - foot(y), FRAME);
            }
        }
        bar(s, [-20., q, low0], [foot(13.4), q, 13.2], 0.16, SILVER);
        // Pale diagonals of the stair and escalator behind the glass.
        if q == face {
            for o in [0., 7.5] {
                let from = [14. - o, q + 1.2, y0 + 0.8];
                let to = [-20. - o, q + 1.2, 7.7];
                bar(s, from, to, 0.22, 0xc4d0d0);
            }
        }
    }
    panel(s, Mat::GLASS, [-20., face, low0], [-20., back, low0], [foot(13.4), back, 13.2], [foot(13.4), face, 13.2], GLASS);
    mass(s, Mat::BASE, 0., (face + back) / 2., FLOOR - 0.3, back - face - 0.6, 0.5, 38., 0xb9bbb7);
    // Tapered metal wall that carries the station name.
    let sign = face - 0.5;
    panel(s, Mat::BASE, [15.8, sign, y0], [20.4, sign, y0], [25., sign - 1.4, roof(25.) + 0.1], [11., sign - 1.4, roof(11.) + 0.1], SILVER);
    panel(s, Mat::BASE, [15.8, sign, y0], [11., sign - 1.4, roof(11.) + 0.1], [11., face, roof(11.)], [15.8, face, y0], 0xb6bab9);
    panel(s, Mat::BASE, [20.4, sign, y0], [25., sign - 1.4, roof(25.) + 0.1], [25., face, roof(25.)], [20.4, face, y0], 0xb6bab9);
    for i in (1..9).map(f64::from) {
        let u = i / 9.;
        let at = 11. + 14. * u;
        bar(s, [15.8 + 4.6 * u, sign - 0.03, y0], [at, sign - 1.43, roof(at)], 0.03, 0x959c9d);
    }
    title(s, 17.7, sign - 1.15, y0 + (roof(18.) - y0) * 0.62, 7.4, -1.);
    // Covered walk of dark steel, from the low end to the bus stop.
    front(s, edge, 40., face + 1., y0, y0 + 3., 1.4, GLASS, FRAME);
    for t in js::through(30., 70., 8.) {
        let q = face - 6.;
        let y = ground(s, t, q);
        for o in [-1.7, 1.7] {
            pillar(s, Mat::PAINT, t, q + o, y - 0.3, y + 3.2, 0.09, 0x4d5355);
        }
        mass(s, Mat::PAINT, t, q, y + 3.25, 4.4, 0.18, 0.14, 0x4d5355);
        if t < 70. {
            panel(
                s,
                Mat::BASE,
                [t, q - 2.3, y + 3.4],
                [t, q + 2.3, y + 3.4],
                [t + 8., q + 2.3, ground(s, t + 8., q) + 3.4],
                [t + 8., q - 2.3, ground(s, t + 8., q) + 3.4],
                0x5b6062,
            );
        }
    }
    mass(s, Mat::GRANITE, 4., face - 1.4, y0 - 0.14, 3.6, 0.3, 50., 0xb6b2aa);
    s.b.box_(Mat::CEMENT, along(s, 4.), across(s, (face + back) / 2.), y0 - 0.2, back - face, 0.5, 48., 0x9fa09c);
}
