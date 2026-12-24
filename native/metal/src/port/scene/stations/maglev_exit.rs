//! src/scene/stations/maglev-exit.ts
//!
//! The way in from the pavement is alike at every maglev stop but the terminal:
//! broad stone steps next to the station wall and an escalator outside them,
//! under a sloping roof of white panels and blue glass, with a flat porch on
//! white posts and a long blue name board. Photos 44079, 44082, 44119, 43237,
//! 43805, 43810 and 44044. Paradise City has two escalators (43802). Widths, heights and the pitch are estimates.
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::WHITE;
use crate::scene::nine_signs::SignKey;
use crate::scene::stations::arex_hall_parts::{bar, bar_in, ground, mass, panel};
use crate::scene::stations::arex_parts::{Shed, across, along};
use crate::scene::stations::maglev_ground::exit_court;

const PALE: u32 = 0xe3e4e0;
const TRIM: u32 = 0xc4c8c8;
const SKY: u32 = 0x86b4d4;
const GREEN: u32 = 0x86b3a6;
#[allow(clippy::too_many_arguments)]
pub fn maglev_exit(s: &Shed, side: &dyn Fn(f64) -> f64, top: f64, under: f64, sign: SignKey, lift: bool, out: f64) {
    let twin = s.st.stop.code == "104";
    let wide = if twin { 6.45 } else { 5.2 };
    // The steps move out to clear a lift, or a road along the wall.
    let x = |o: f64| side(o + out);
    let b = s.b;
    let low = ground(s, top - 8., x(2.6));
    let drop = under - low;
    let run = js::max(3., drop * 1.75);
    let foot = top - run;
    let p = |t: f64, o: f64, y: f64| [t, x(o), y];
    let at = |e: f64| top - run * e;
    let h = |e: f64| under - drop * e;
    let head = 2.75;
    let porch = foot - 3.6;
    let back = top + 2.;
    let eave = low + head;
    exit_court(s, &x, top, porch, out);
    // Steps by the wall, escalator outside, a pale kerb between them.
    let n = js::max(2., js::round(drop / 0.17));
    for i in js::range(0., n) {
        mass(s, Mat::CEMENT, at((i + 0.5) / n), x(1.65), h((i + 1.) / n) - 0.1, 2.5, 0.2, run / n + 0.02, 0xa09f98);
    }
    let (flights, sides, lines, posts): (&[f64], &[f64], &[f64], &[f64]) = if twin {
        (&[4.15, 5.4], &[3.55, 4.775, 6.], &[1.4, 2.7, 4., 5.3], &[3.24, 6.28])
    } else {
        (&[4.15], &[3.55, 4.75], &[1.4, 2.7, 4.], &[3.24])
    };
    for &o in flights {
        for i in js::range(0., n) {
            mass(s, Mat::BASE, at((i + 0.5) / n), x(o), h((i + 1.) / n) - 0.1, 1., 0.2, run / n + 0.02, 0x34383b);
        }
    }
    for &o in sides {
        panel(s, Mat::GLASS, p(top, o, under + 0.1), p(foot, o, low + 0.1), p(foot, o, low + 1.), p(top, o, under + 1.), 0x3f8f7a);
        panel(s, Mat::BASE, p(top, o, under - 0.25), p(foot, o, low - 0.1), p(foot, o, low + 0.12), p(top, o, under + 0.12), TRIM);
        bar(s, p(top, o, under + 1.02), p(foot, o, low + 1.02), 0.045, 0x1c1f21);
        bar(s, p(foot, o, low + 1.02), p(foot - 0.7, o, low + 1.), 0.045, 0x1c1f21);
        mass(s, Mat::GLASS, foot - 0.35, x(o), low + 0.55, 0.03, 0.9, 0.7, 0x3f8f7a);
    }
    for o in [0.42, 2.92] {
        bar_in(s, Mat::STEEL, p(top, o, under + 0.95), p(foot, o, low + 0.95), 0.035, TRIM);
    }
    // Both sides: a deep white string below, panes above it and a white eave.
    for o in [0.15, wide] {
        panel(s, Mat::BASE, p(back, o, under - 0.75), p(top, o, under - 0.75), p(top, o, under + 0.3), p(back, o, under + 0.3), PALE);
        panel(s, Mat::BASE, p(top, o, under - 0.75), p(foot + 0.6, o, low - 0.1), p(foot, o, low + 0.3), p(top, o, under + 0.3), PALE);
        panel(
            s,
            Mat::GLASS,
            p(back, o, under + 0.3),
            p(top, o, under + 0.3),
            p(top, o, under + head - 0.39),
            p(back, o, under + head - 0.39),
            GREEN,
        );
        panel(s, Mat::GLASS, p(top, o, under + 0.3), p(foot, o, low + 0.3), p(foot, o, eave - 0.39), p(top, o, under + head - 0.39), GREEN);
        let line = [[back, under + head], [top, under + head], [foot, eave], [porch, eave]];
        for (i, pair) in line.windows(2).enumerate() {
            let ([a, y], [c, v]) = (pair[0], pair[1]);
            let l = if i == 2 { 0.62 } else { 0.38 };
            panel(s, Mat::BASE, p(a, o, y - l), p(c, o, v - l), p(c, o, v + 0.12), p(a, o, y + 0.12), PALE);
        }
        let m = js::max(2., js::round(run / 1.5));
        for i in js::range_to(0., m) {
            bar(s, p(at(i / m), o, h(i / m) + 0.25), p(at(i / m), o, h(i / m) + head), 0.05, TRIM);
        }
        bar(s, p(top, o, under + 1.35), p(foot, o, low + 1.35), 0.03, TRIM);
        // Low rail with panes round the porch.
        panel(
            s,
            Mat::GLASS,
            p(foot, o, low + 0.2),
            p(porch + 1.1, o, low + 0.2),
            p(porch + 1.1, o, low + 0.95),
            p(foot, o, low + 0.95),
            GREEN,
        );
        bar_in(s, Mat::STEEL, p(foot, o, low + 1.02), p(porch + 1.1, o, low + 1.02), 0.03, TRIM);
    }
    // Roof: a strip of blue glass across every second panel of the slope.
    let strips = js::max(4., 2. * js::round(run / 1.7));
    for i in js::range(0., strips) {
        let e = i / strips;
        let g = (i + 1.) / strips;
        let glass = i % 2. == 1.;
        panel(
            s,
            Mat::BASE,
            p(at(e), 0.15, h(e) + head + 0.1),
            p(at(g), 0.15, h(g) + head + 0.1),
            p(at(g), wide, h(g) + head + 0.1),
            p(at(e), wide, h(e) + head + 0.1),
            if glass { SKY } else { PALE },
        );
        if glass {
            for &o in lines {
                bar(s, p(at(e), o, h(e) + head + 0.12), p(at(g), o, h(g) + head + 0.12), 0.03, PALE);
            }
        }
    }
    for [a, c, y] in [[back, top, under], [foot, porch, low]] {
        panel(
            s,
            Mat::BASE,
            p(a, 0.15, y + head + 0.1),
            p(c, 0.15, y + head + 0.1),
            p(c, wide, y + head + 0.1),
            p(a, wide, y + head + 0.1),
            PALE,
        );
        if y == low {
            panel(
                s,
                Mat::PAINT,
                p(a, 0.15, y + head - 0.5),
                p(c, 0.15, y + head - 0.5),
                p(c, wide, y + head - 0.5),
                p(a, wide, y + head - 0.5),
                0xb9c6cb,
            );
        }
    }
    // Landing outside the concourse, with its dark way in.
    mass(s, Mat::CEMENT, (back + top) / 2., x(wide / 2. + 0.1), under - 0.1, wide - 0.1, 0.2, back - top, 0xa7a9a5);
    mass(s, Mat::BASE, (back + top) / 2., side(0.12), under + 1.1, 0.04, 2.2, 1.7, 0x272d31);
    // Porch: two shallow steps, three posts in front and the name above them.
    mass(s, Mat::CEMENT, (foot + porch) / 2. - 0.1, x(wide / 2. + 0.1), low - 0.35, wide + 0.5, 0.75, foot - porch + 0.5, 0xb0aea6);
    mass(s, Mat::CEMENT, (foot + porch) / 2. - 0.25, x(wide / 2. + 0.1), low - 0.5, wide + 1.1, 0.75, foot - porch + 1.3, 0xb7b4ab);
    mass(s, Mat::CEMENT, porch + 0.3, x(wide / 2. + 0.1), low + 0.03, wide, 0.02, 0.3, 0xd9a92c);
    for o in [0.32, 3.24, wide - 0.17] {
        mass(s, Mat::BASE, porch + 0.45, x(o), low + (head - 0.5) / 2., 0.17, head - 0.5, 0.17, 0xeceeea);
    }
    for o in [0.32, wide - 0.17] {
        mass(s, Mat::BASE, foot - 0.3, x(o), low + (head - 0.5) / 2., 0.14, head - 0.5, 0.14, 0xeceeea);
    }
    mass(s, Mat::BASE, porch, x(wide / 2. + 0.08), eave - 0.25, wide + 0.3, 0.76, 0.12, PALE);
    mass(s, Mat::BASE, porch - 0.1, x(wide / 2. + 0.08), eave - 0.02, 4.1, 0.86, 0.14, 0x1f62c4);
    b.face(
        sign,
        along(s, porch - 0.18),
        across(s, x(wide / 2. + 0.08)),
        eave - 0.02,
        4.,
        0.8,
        if b.course.dir > 0. { 0. } else { PI },
        WHITE,
        0.,
    );
    // Yellow and black tape on the posts of the escalators, 43802 and 43237.
    for &o in posts {
        for i in js::range(0., 5.) {
            let tape = if i % 2. != 0. { 0x1d1f20 } else { 0xe0b325 };
            mass(s, Mat::PAINT, porch + 0.36, x(o), low + 1.3 + i * 0.2, 0.18, 0.1, 0.02, tape);
        }
    }
    // A small blue blade points to the platforms from the outer corner.
    mass(s, Mat::BASE, porch + 0.3, x(wide + 0.85), eave - 0.62, 1.3, 0.34, 0.1, 0x2f7fd0);
    if out != 0. {
        // The landing reaches back to the wall.
        for (y, h, color) in [(under - 0.22, 1.06, PALE), (under + head, 0.24, PALE)] {
            mass(s, Mat::BASE, (back + top) / 2., side(out / 2. + 0.1), y, out + 0.2, h, back - top, color);
        }
        panel(
            s,
            Mat::GLASS,
            [top, side(0.05), under + 0.3],
            [top, x(0.15), under + 0.3],
            [top, x(0.15), under + 1.2],
            [top, side(0.05), under + 1.2],
            GREEN,
        );
        panel(
            s,
            Mat::GLASS,
            [back, side(0.05), under + 0.3],
            [back, x(0.15), under + 0.3],
            [back, x(0.15), under + head - 0.1],
            [back, side(0.05), under + head - 0.1],
            GREEN,
        );
    }
    if !lift {
        return;
    }
    // Glazed lift up to the landing: photos 43805 and 44044.
    let t = top - 1.35;
    let q = side(1.55);
    let roof = s.f + 1.2;
    let base = low - 0.6;
    mass(s, Mat::GLASS, t, q, (base + roof) / 2., 2.5, roof - base, 2.5, 0x4b95bd);
    mass(s, Mat::GLASS, t, q, (base + roof) / 2., 2.3, roof - base, 2.3, 0x3a7fa8);
    for u in [-1.25, 1.25] {
        for v in [-1.25, 1.25] {
            mass(s, Mat::BASE, t + u, q + v, (base + roof) / 2., 0.16, roof - base, 0.16, 0xdfe3e4);
        }
    }
    for y in js::upto(low + 2.3, roof - 0.5, 1.5) {
        mass(s, Mat::BASE, t, q, y, 2.62, 0.1, 2.62, 0xdfe3e4);
    }
    mass(s, Mat::BASE, t, q, roof + 0.12, 2.8, 0.5, 2.8, 0xd3d8da);
    mass(s, Mat::STEEL, t - 1.27, q, low + 1.05, 1.2, 2.1, 0.06, 0xaeb6ba);
}
