//! Anyang (P147) from the square on the west side.
//!
//! Photographs 19093, 28734, 25876, 26994, 27959, 26042 and 47141 (2020 to
//! 2023): walls of dark granite, a long box of green glass laid in louvres on
//! top of them, a lens-shaped steel canopy between two raking white pylons and,
//! behind it all, a white space truss with a row of membrane cones. South of a
//! recess stand a glass stair tower and a lower wing. The length follows the
//! OSM footprint; heights are read off the doors and a bus and are estimates.
use super::street_face::{StreetFace, board, cut_letters, entrance_board, poster, spaced};
use crate::canvas::css;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::seoul_facades::tree;

const PANEL: Mat = mat("front-panel");
const DARK: u32 = 0x5b6064;
const JOINT: u32 = 0x2f3335;
const GLASS: u32 = 0x5c9a8c;
const LOUVRE: u32 = 0x86bcae;
const WHITE_STEEL: u32 = 0xe4e9e7;
const PINK_STONE: u32 = 0xa38c7d;

/// Glass laid in slats in front of a white frame, as over the entrance.
fn louvres(f: &StreetFace, [a, z]: [f64; 2], v: f64, [low, high]: [f64; 2]) {
    f.slab(Mat::STEEL, [a, z], [v - 0.9, v - 0.8], [low, high], GLASS);
    for x in js::through(a, z, (z - a) / js::round((z - a) / 2.1)) {
        f.box_(Mat::PAINT, x, v - 0.42, (low + high) / 2., 0.09, high - low, 0.72, WHITE_STEEL);
    }
    let rows = js::round((high - low) / 0.62);
    let rise = (high - low) / rows;
    for j in js::range(0., rows) {
        let y = low + rise * j;
        // Each slat leans out at its foot.
        f.quad(Mat::STEEL, [[a, v, y + 0.03], [z, v, y + 0.03], [z, v - 0.24, y + rise * 0.8], [a, v - 0.24, y + rise * 0.8]], if j as i64 % 3 == 0 { GLASS } else { LOUVRE }, 2.);
        f.box_(Mat::PAINT, (a + z) / 2., v - 0.1, y, z - a, 0.05, 0.07, WHITE_STEEL);
    }
    for y in [low, high] {
        f.box_(Mat::PAINT, (a + z) / 2., v - 0.4, y, z - a + 0.2, 0.16, 0.95, WHITE_STEEL);
    }
}
/// Wall of dark granite slabs with open joints.
fn dark_wall(f: &StreetFace, [a, z]: [f64; 2], v: f64, [low, high]: [f64; 2]) {
    f.slab(PANEL, [a, z], [v - 0.3, v], [low, high], DARK);
    for y in js::upto(js::max(low, 0.) + 0.9, high - 0.2, 0.9) {
        f.slab(Mat::BASE, [a, z], [v, v + 0.008], [y - 0.012, y + 0.012], JOINT);
    }
    for x in js::upto(a + 1.2, z, 1.2) {
        f.slab(Mat::BASE, [x - 0.01, x + 0.01], [v, v + 0.008], [low, high], JOINT);
    }
}

/// `half` is half the length of the footprint and `top` its roof.
pub fn anyang_front(f: &StreetFace, half: f64, top: f64) {
    let b = f.b;
    let low = -2.;
    let (left, long, recess, right) = (-half, 8., 31., half);
    let sill = 6.9;
    let (mid, gap) = (-15., 6.8);

    // Ground floor on either side of the way in.
    dark_wall(f, [left, mid - gap], 0.6, [low, sill]);
    dark_wall(f, [mid + gap, long], 0.6, [low, sill]);
    f.slab(PANEL, [mid - gap, mid + gap], [0.2, 0.6], [6., sill], DARK);
    // Square peepholes in the granite, in slanting rows.
    for i in js::range(0., 7.) {
        for j in js::range(0., 3.) {
            f.slab(Mat::DIM, [mid + gap + 1. + j * 1.3 + i % 2. * 0.5, mid + gap + 1.26 + j * 1.3 + i % 2. * 0.5], [0.6, 0.62], [0.9 + i * 0.82, 1.16 + i * 0.82], 0xb9b49c);
        }
    }
    louvres(f, [left, long], 1.7, [sill, top - 0.8]);
    f.slab(Mat::BASE, [left, long], [0.2, 1.7], [sill - 0.25, sill - 0.05], 0xb8bdbb);
    f.slab(Mat::PAINT, [left - 0.2, long + 0.3], [-1., 2.1], [top - 0.75, top - 0.5], 0xd3d9d7);

    // Way in, open two storeys high, between piers of reddish stone.
    f.slab(PANEL, [mid - gap, mid + gap], [0.02, 0.06], [low, 6.], 0xc9bfae);
    for x in [-gap + 0.45, -gap / 3., gap / 3., gap - 0.45] {
        f.slab(PANEL, [mid + x - 0.45, mid + x + 0.45], [0.05, 0.95], [low, 6.], PINK_STONE);
    }
    f.slab(PANEL, [mid - gap, mid + gap], [0.05, 0.9], [5.5, 6.1], PINK_STONE);
    f.glazing([mid - gap + 1., mid + gap - 1.], 0.12, [3.9, 5.4], [1.6, 1.5], 0x6e8f8a, 0xb9c1bf);
    f.slab(Mat::DIM, [mid - gap + 1., mid + gap - 1.], [0.12, 0.14], [2.6, 2.7], 0xf0eadb);
    f.doorway([mid - 1.9, mid + 1.9], 0.1, 2.5, 0xb9c1c3);
    f.doorway([mid + 2.9, mid + 5.7], 0.1, 2.5, 0xb9c1c3);
    // Moving stair up to the hall behind the left pier.
    f.quad(Mat::STEEL, [[mid - 5.7, 0.16, 0.], [mid - 5.1, 0.16, 0.], [mid - 2.9, 0.16, 5.3], [mid - 3.5, 0.16, 5.3]], 0x31403f, 2.);
    f.rod([mid - 5.8, 0.24, 1.], [mid - 3.6, 0.24, 5.4], 0.05, 0x22282a);
    f.rod([mid - 5., 0.24, 0.9], [mid - 2.8, 0.24, 5.3], 0.05, 0x22282a);
    let gate = entrance_board(b, "anyang-way-in", &[("1", "#3a6fc4")], ["안양", "Anyang", "安養"], "1");
    f.box_(Mat::PAINT, mid + 1.4, 0.3, 3.2, 6.1, 0.72, 0.16, 0x1d4f9e);
    f.sign(gate, mid + 1.4, 0.39, 3.2, 6., 0.69);

    // Lens of folded steel: its front edge and its back are arcs.
    let (reach, base) = (9.6, 6.7);
    let front = |t: f64| [mid + reach * t, 1.2 + 4.9 * js::sqrt(js::max(0., 1. - t * t)), base + 0.9 * (1. - t * t)];
    let n = 28.;
    for i in js::range(0., n) {
        let (p, q) = (front(i / n * 2. - 1.), front((i + 1.) / n * 2. - 1.));
        let back = |r: [f64; 3]| [r[0], 0.6, r[2] + 0.12];
        f.quad(Mat::STEEL, [p, q, back(q), back(p)], 0xb9b1a6, 2.);
        let up = |r: [f64; 3]| [r[0], r[1], r[2] + 0.1];
        f.quad(Mat::STEEL, [up(p), up(q), [q[0], 0.6, q[2] + 0.5], [p[0], 0.6, p[2] + 0.5]], 0xa9adac, 2.);
        f.quad(Mat::STEEL, [p, q, up(q), up(p)], 0xd8d9d6, 2.);
        if i % 4. == 2. {
            f.box_(Mat::LAMP, p[0], 1.2 + (p[1] - 1.2) * 0.55, p[2] + 0.02, 0.22, 0.05, 0.22, 0xfff3d8);
        }
    }
    // Two flat pylons lean towards each other through the canopy.
    for o in [-1., 1.] {
        let edge = |y: f64, w: f64| {
            let k = y / 10.6;
            (mid + o * (8. - 1.7 * k) + w * (1. - 0.72 * k) * 0.62, 4.3 - 1.9 * k)
        };
        for (y, h, color) in [(-0.3, 2.6, 0xb7d3df), (2.6, 5.4, 0xd6e3e6), (5.4, 10.6, 0xe9edec)] {
            for side in [-1., 1.] {
                let ([p, q], [r, s]) = ([edge(y, -1.), edge(y, 1.)], [edge(h, -1.), edge(h, 1.)]);
                let v = side * 0.17;
                f.quad(Mat::PAINT, [[p.0, p.1 + v, y], [q.0, q.1 + v, y], [s.0, s.1 + v, h], [r.0, r.1 + v, h]], color, 2.);
                let ((p, u), (r, w)) = (edge(y, side), edge(h, side));
                f.quad(Mat::PAINT, [[p, u - 0.17, y], [p, u + 0.17, y], [r, w + 0.17, h], [r, w - 0.17, h]], color, 2.);
            }
        }
    }
    let name = cut_letters(b, "anyang-letters", [1024., 448.], &[("안양역", 0.33, 0.52, 0.5, 0x3a66a6), ("Anyang Station 安養驛", 0.8, 0.22, 0., 0x4a72ab)]);
    let rim = cut_letters(b, "anyang-letters-rim", [1024., 448.], &[("안양역", 0.33, 0.55, 0.45, 0xe9efef), ("Anyang Station 安養驛", 0.8, 0.235, 0., 0xe9efef)]);
    f.letters(rim, mid, 2.12, 10.7, 9.4, 4.1, 0.2);
    f.sign(name, mid, 2.15, 10.7, 9.4, 4.1);

    // Shop entrance in the north under a dark roof that swings up.
    let shop = |t: f64| [left + 1. + 16. * t, 4.6 + 1.5 * t * t];
    for i in js::range(0., 12.) {
        let ([p, y], [q, h]) = (shop(i / 12.), shop((i + 1.) / 12.));
        f.quad(Mat::STEEL, [[p, 5.4, y], [q, 5.4, h], [q, 0.4, h + 0.2], [p, 0.4, y + 0.2]], 0x2d2f31, 2.);
        f.quad(Mat::STEEL, [[p, 5.4, y], [q, 5.4, h], [q, 5.4, h + 0.75], [p, 5.4, y + 0.75]], 0x3a3d3f, 2.);
        f.quad(Mat::STEEL, [[p, 5.4, y + 0.75], [q, 5.4, h + 0.75], [q, 0.4, h + 0.9], [p, 0.4, y + 0.9]], 0x3a3d3f, 2.);
    }
    f.glazing([left + 2.5, left + 14.5], 0.7, [0., 4.2], [1.5, 2.1], 0x6b6a58, 0x26292b);
    f.doorway([left + 6., left + 10.4], 0.76, 2.6, 0x26292b);
    let mall = cut_letters(b, "anyang-mall", [1024., 160.], &[("별빛상점가", 0.5, 0.86, 0.1, 0xc7342f)]);
    f.letters(mall, left + 11., 5.5, 7., 7.6, 1.19, 0.1);
    // Bank of the first floor, and the guide map of the town.
    let bank = cut_letters(b, "anyang-bank", [768., 128.], &[("햇살가득은행", 0.5, 0.8, 0.06, 0xe8ebec)]);
    f.letters(bank, mid - gap - 5.2, 0.72, 5.4, 5.2, 0.87, 0.06);
    let plan = board(b, "anyang-town-map", [1024., 560.], 0.5, |p, w, h| {
        p.set_fill_style(css("#eef0e2"));
        p.fill_rect(0., 0., w, h);
        let rng = random(147.);
        for i in 0..90 {
            p.set_fill_style(css(["#d9e4b8", "#f3dfa0", "#cfe0ea", "#ecd2c4"][i % 4]));
            p.fill_rect(rng.next() * w * 0.94, h * 0.16 + rng.next() * h * 0.74, 30. + rng.next() * 90., 20. + rng.next() * 60.);
        }
        p.set_stroke_style(css("#ffffff"));
        for i in 0..14 {
            p.set_line_width(if i % 4 == 0 { 14. } else { 6. });
            p.begin_path();
            let y = h * (0.18 + 0.06 * i as f64);
            if i % 2 == 0 {
                p.move_to(0., y);
                p.line_to(w, y + (rng.next() - 0.5) * 160.);
            } else {
                let x = w * (0.05 + 0.07 * i as f64);
                p.move_to(x, 0.);
                p.line_to(x + (rng.next() - 0.5) * 200., h);
            }
            p.stroke();
        }
        p.set_stroke_style(css("#4d8fc4"));
        p.set_line_width(18.);
        p.begin_path();
        p.move_to(w * 0.72, 0.);
        p.line_to(w * 0.6, h * 0.5);
        p.line_to(w * 0.68, h);
        p.stroke();
        p.set_fill_style(css("#2f6fb4"));
        p.fill_rect(0., 0., w, h * 0.13);
        p.set_fill_style(css("#fff"));
        spaced(p, "안양역 둘레 안내도", [w / 2., h * 0.07], h * 0.085, 0.04, w * 0.9);
    });
    f.box_(Mat::PAINT, 2.6, 0.75, 4., 8.6, 4.8, 0.24, 0xb08e4c);
    f.sign(plan, 2.6, 0.88, 4., 8.2, 4.4);

    // Recess: dark stone, a set-back glass wall and the stair tower.
    f.slab(PANEL, [long, recess], [-0.3, 0.1], [low, 4.6], 0x9c978c);
    f.glazing([long + 1.5, recess - 5.6], 0.16, [0., 3.6], [2., 2.8], 0x5f6f6c, 0xc4c8c5);
    f.glazing([long, recess - 4.8], 0.1, [5., top - 1.1], [2.1, 1.5], GLASS, 0xb4c9c3);
    f.glazing([recess - 4.8, recess], 1.5, [4.6, top + 1.4], [1.6, 1.3], 0x4f8d80, 0xb4c9c3);
    for x in [recess - 4.8, recess] {
        f.slab(Mat::STEEL, [x - 0.04, x + 0.04], [0., 1.5], [4.6, top + 1.4], 0x4f8d80);
    }
    f.slab(Mat::BASE, [recess - 5., recess + 0.2], [-0.6, 1.7], [top + 1.4, top + 1.7], 0xb4bab7);
    f.slab(Mat::BASE, [recess - 5., recess + 0.2], [-0.2, 1.7], [4.3, 4.6], 0x9c978c);
    // Lower wing under sloping glass.
    f.slab(PANEL, [recess, right], [-0.3, 0.1], [low, 4.4], 0x8d8980);
    f.glazing([recess + 1., right - 1.], 0.16, [0.4, 3.4], [2.4, 3.], 0x3e4a49, 0xaab0ad);
    f.glazing([recess, right], 0.9, [4.6, top - 3.6], [1.9, 1.35], 0x4c8477, 0xb4c9c3);
    f.slab(Mat::BASE, [recess, right], [-0.3, 1.], [4.35, 4.6], 0xb4bab7);
    for i in js::range(0., 12.) {
        let w = (right - recess) / 12.;
        let x = recess + i * w;
        f.quad(Mat::STEEL, [[x, 0.9, top - 3.6], [x + w, 0.9, top - 3.6], [x + w, -3.2, top - 1.4], [x, -3.2, top - 1.4]], 0x78a99c, 2.);
        f.rod([x, 0.92, top - 3.55], [x, -3.2, top - 1.35], 0.06, WHITE_STEEL);
    }

    // Space truss over the hall and the row of cones on it.
    let (from, to) = (mid - 23., mid + 37.);
    let bays = 20.;
    let step = (to - from) / bays;
    for v in [-2.5, -9., -15.5] {
        for (y, r) in [(top + 0.7, 0.09), (top + 2.5, 0.11)] {
            f.rod([from, v, y], [to, v, y], r, WHITE_STEEL);
        }
        for i in js::range(0., bays) {
            let x = from + i * step;
            f.rod([x, v, top + 2.5], [x + step / 2., v, top + 0.7], 0.055, WHITE_STEEL);
            f.rod([x + step / 2., v, top + 0.7], [x + step, v, top + 2.5], 0.055, WHITE_STEEL);
        }
    }
    for i in js::through(0., bays, 2.) {
        let x = from + i * step;
        f.rod([x, -2.5, top + 2.5], [x, -15.5, top + 2.5], 0.07, WHITE_STEEL);
        f.rod([x, -2.5, top - 0.6], [x, -2.5, top + 0.7], 0.08, WHITE_STEEL);
    }
    let cones = 7.;
    let w = (to - from) / cones;
    for i in js::range(0., cones) {
        let m = from + (i + 0.5) * w;
        let sides = 16.;
        // The skirt is square and sags towards the mast.
        let rim = |t: f64| {
            let (c, s) = (js::cos(t), js::sin(t));
            let k = 1. / js::max(js::abs(c), js::abs(s));
            [m + c * k * w / 2., -9. + s * k * 6.5, top + 2.62]
        };
        let ring = |t: f64, k: f64| {
            let p = rim(t);
            [m + (p[0] - m) * k, -9. + (p[1] + 9.) * k, top + 2.62 + 2.9 * (1. - k) * (1. - k)]
        };
        for j in js::range(0., sides) {
            let (t, u) = (j * 2. * PI / sides, (j + 1.) * 2. * PI / sides);
            for (p, q) in [(1., 0.62), (0.62, 0.3), (0.3, 0.06)] {
                f.quad(Mat::PAINT, [ring(t, p), ring(u, p), ring(u, q), ring(t, q)], 0xeef0ec, 2.);
            }
        }
        f.pole(Mat::STEEL, m, -9., [top + 4.9, top + 5.6], 0.12, 0xc9cecb);
    }
    square(f, half, mid);
}

fn square(f: &StreetFace, half: f64, mid: f64) {
    let brick = f.worn();
    f.pave(brick, [mid - 17., 9.], [1., 17.], 0xb0705a, 3., 0.);
    f.pave(brick, [-half, mid - 17.], [1., 13.], 0x9b9891, 3., 0.);
    f.pave(brick, [9., half], [1., 13.], 0xa5a29a, 3., 0.);
    // Ochre round in the paving in front of the canopy.
    let n = 20.;
    let point = |i: f64, r: f64| {
        let (a, v) = (mid - 4. + r * js::cos(i * 2. * PI / n), 11. + r * 0.62 * js::sin(i * 2. * PI / n));
        [a, v, f.ground(a, v) + 0.03]
    };
    for i in js::range(0., n) {
        for (r, q) in [(0.05, 2.6), (2.6, 5.2)] {
            f.quad(brick, [point(i, r), point(i + 1., r), point(i + 1., q), point(i, q)], 0xc49a55, 3.);
        }
    }
    let rng = random(1470.);
    for (i, a) in [15., 22.5, 38., 45., 52.].into_iter().enumerate() {
        let v = if i < 2 { 9. } else { 7.5 };
        if a < half && f.free(a, v, 2.) {
            let p = f.at(a, v, f.ground(a, v));
            tree(f.b, p.x, p.y, p.z, 6.2 + (i % 3) as f64 * 0.7, &rng, 1., false);
        }
    }
    dome(f, 47., 17.5, 4.3);
}

/// Globe of green glass over the stairs to the shops underground.
fn dome(f: &StreetFace, a: f64, v: f64, r: f64) {
    if !f.free(a, v, r + 0.6) {
        return;
    }
    let y = f.ground(a, v);
    let ring = |i: f64, j: f64| {
        let (t, u) = (i * 2. * PI / 20., -0.62 + j * (PI / 2. + 0.62) / 8.);
        [a + r * js::cos(u) * js::cos(t), v + r * js::cos(u) * js::sin(t), y + r * 0.6 + r * js::sin(u)]
    };
    f.pole(Mat::GRANITE, a, v, [y - 0.5, y + 0.32], r * 0.86, 0x9d9a92);
    for i in js::range(0., 20.) {
        for j in js::range(0., 8.) {
            let (p, q, s, t) = (ring(i, j), ring(i + 1., j), ring(i + 1., j + 1.), ring(i, j + 1.));
            f.quad(Mat::GLASS, [p, q, s, t], 0x5f9d86, 2.);
            f.rod(p, q, 0.035, 0x7fae9c);
            if i % 2. == 0. {
                f.rod(p, t, 0.05, 0x8fbcab);
            }
        }
    }
}

/// Dark department store north of the hall, set back in steps. `half` is half
/// its length, `room` the depth between its wall and the tracks.
pub fn anyang_store(f: &StreetFace, half: f64, room: f64, top: f64) {
    let b = f.b;
    let low = -2.;
    // The wall by the hall is the plane of `f`; the north end stands 16 m out.
    // South of the tracks' stairs only the part beside the platforms goes on.
    let (north, corner, south) = (-half, half - 23., half + 18.);
    f.slab(PANEL, [half, south], [-room, 0.], [low, top], 0x565a5e);
    f.slab(Mat::BASE, [half - 0.1, south + 0.1], [-room, 0.3], [top, top + 0.4], 0x6a6e71);
    for ([a, z], v) in [([north, corner], 16.), ([corner, south - 20.], 10.)] {
        f.slab(PANEL, [a, z], [-room, v - 0.1], [low, top], 0x565a5e);
        dark_wall(f, [a, z], v, [low, top]);
        f.slab(Mat::BASE, [a - 0.1, z + 0.1], [-room, v + 0.1], [top, top + 0.4], 0x6a6e71);
    }
    dark_wall(f, [south - 20., south], 0.2, [low, top]);
    // Side walls show the same joints towards the square in the south.
    for (a, v, u) in [(south - 20., 0.2, 10.), (corner, 10., 16.)] {
        for y in js::upto(1.8, top, 1.8) {
            f.slab(Mat::BASE, [a, a + 0.012], [v, u], [y - 0.014, y + 0.014], JOINT);
        }
    }
    // Lift tower over the roof, with a lit board near its top.
    let (t, w) = (corner - 9., 5.5);
    f.slab(PANEL, [t - w, t + w], [4., 17.4], [low, top + 10.], 0x4b5055);
    for y in js::upto(1.5, top + 10., 3.) {
        f.slab(Mat::STEEL, [t - w + 0.5, t + w - 0.5], [17.4, 17.44], [y, y + 2.6], 0x3d5868);
    }
    let ad = poster(b, "anyang-store-tall", [640., 640.], "#d8d2c4", "#7a3440", &[("겨울맞이", 0.32, 0.2), ("따뜻한 하루", 0.62, 0.14)]);
    f.box_(Mat::STEEL, t, 17.6, top - 13., 9.4, 9.4, 0.3, 0x1f2224);
    f.sign(ad, t, 17.78, top - 13., 9., 9.);
    // Round openings, a window behind a white frame, and the cinema's name.
    for i in js::range(0., 4.) {
        let a = south - 17. + i * 4.6;
        for (r, o, color) in [(1.05, 0.24, 0xb9bdbe), (0.86, 0.27, 0x9fb4bd)] {
            disc(f, a, 0.2 + o - 0.2, top - 6. - i * 0.9, r, color);
        }
    }
    f.glazing([south - 13., south - 4.5], 0.4, [top - 21., top - 9.4], [2.8, 2.9], 0x7f97a3, 0xdfe4e5);
    for x in [south - 14.6, south - 13., south - 8.8] {
        f.rod([x, 1.1, top - 22.], [x, 1.1, top - 8.6], 0.12, 0xe6eaea);
    }
    for y in [top - 21., top - 15.2, top - 9.4] {
        f.rod([south - 15.4, 1.1, y], [south - 4., 1.1, y], 0.12, 0xe6eaea);
    }
    let cinema = cut_letters(b, "anyang-cinema", [1024., 192.], &[("달빛시네마", 0.5, 0.82, 0.06, 0xcf3a35)]);
    f.letters(cinema, south - 30., 10.2, top - 3.4, 11., 2.06, 0.1);
    // Shop windows under a curved dark visor.
    for ([a, z], v) in [([north + 2., corner - 1.], 16.), ([corner + 1., south - 21.], 10.)] {
        f.glazing([a, z], v + 0.06, [0.2, 4.4], [2.6, 4.2], 0x4c4f49, 0x26292b);
        f.slab(Mat::DIM, [a + 0.4, z - 0.4], [v + 0.08, v + 0.1], [4.5, 4.62], 0xf3ead2);
        f.slab(Mat::STEEL, [a - 0.6, z + 0.6], [v, v + 2.2], [4.9, 5.7], 0x2d3033);
    }
}
fn disc(f: &StreetFace, a: f64, v: f64, y: f64, r: f64, color: u32) {
    let n = 18.;
    let rim = |i: f64| [a + r * js::cos(i * 2. * PI / n), v, y + r * js::sin(i * 2. * PI / n)];
    for i in js::range(0., n / 2.) {
        f.quad(Mat::STEEL, [rim(i * 2.), rim(i * 2. + 1.), rim(i * 2. + 2.), [a, v, y]], color, 1.);
    }
}
