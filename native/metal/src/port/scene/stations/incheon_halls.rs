//! Features that only one ticket hall of the Incheon lines has, read from
//! photographs. Sizes and the places along the hall are estimates.
//! See docs/seoul-concourse.md.
use crate::canvas::{Align, Baseline, canvas_map, css};
use crate::geom::{Color, color};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::airport_stations::sky_pane;
use crate::scene::geometry::{Batch, HALF, P, WHITE, tint};
use crate::scene::stations::incheon1_guide::seoul;
use crate::scene::stations::incheon2::stone;
use crate::scene::stations::nine_ceiling::Room;
use crate::scene::stations::own_halls::Post;
use crate::scene::stations::platform_form::louver_material;
use std::sync::Arc;

/// What the features have to know of the hall besides its walls.
pub struct Upper {
    /// Extra height of the hall beyond `loft`.
    pub tall: f64,
    pub loft: f64,
    /// Both ends of the row of ticket machines on the left wall.
    pub machines: [f64; 2],
}

/// Point `i` of `n` on a circle, in the order that `turned` faces outwards.
fn around(i: f64, n: f64, r: f64) -> [f64; 2] {
    let t = PI * 2. * i / n;
    [-js::cos(t) * r, js::sin(t) * r]
}
/// A body of revolution from pairs of radius and height, seen from outside.
fn turned(b: &Batch, key: Mat, [d, x, y]: [f64; 3], outline: &[[f64; 2]], color: u32) {
    const N: f64 = 20.;
    for pair in outline.windows(2) {
        let ([r0, h0], [r1, h1]) = (pair[0], pair[1]);
        for i in js::range(0., N) {
            let p = |i: f64, r: f64, h: f64| {
                let [u, v] = around(i, N, r);
                b.coord(d + u, x + v, y + h)
            };
            b.quad(key, p(i, r0, h0), p(i + 1., r0, h0), p(i + 1., r1, h1), p(i, r1, h1), color, 1.);
        }
    }
}
/// A ring of straight rods.
fn ring(b: &Batch, [d, x, h]: [f64; 3], r: f64, thick: f64, n: f64, color: u32) {
    let p = |i: f64| {
        let [u, v] = around(i, n, r);
        b.coord(d + u, x + v, h)
    };
    for i in js::range(0., n) {
        b.rod(Mat::PAINT, p(i), p(i + 1.), thick, color, 0.);
    }
}

/// Incheon City Hall: a navy basket of ribs on a pole, with a round plate
/// aslant in it (#47019, #41988, #29096).
fn basket(b: &Batch, d: f64, x: f64, rim: f64, roof: f64, r: f64) {
    const NAVY: u32 = 0x1d2748;
    let deep = r * 0.62;
    let dip = |k: f64| rim - deep * (1. - k * k);
    b.pole(Mat::PAINT, d, x, (rim - deep + roof) / 2., 0.045, roof - rim + deep, NAVY);
    b.pole(Mat::PAINT, d, x, rim - deep - 0.03, 0.13, 0.14, NAVY);
    ring(b, [d, x, rim], r, 0.035, 20., NAVY);
    for k in [0.72, 0.42] {
        ring(b, [d, x, dip(k)], r * k, 0.02, 16., NAVY);
    }
    for i in js::range(0., 16.) {
        let p = |k: f64| {
            let [u, v] = around(i, 16., r * k);
            b.coord(d + u, x + v, dip(k))
        };
        for [k, l] in [[0.08, 0.42], [0.42, 0.72], [0.72, 1.]] {
            b.rod(Mat::PAINT, p(k), p(l), 0.02, NAVY, 0.);
        }
    }
    b.box_r(Mat::PAINT, d + r * 0.36, x + r * 0.3, rim - 0.02, r * 0.66, 0.035, r * 0.66, NAVY, 0.6, 0.5, 0.);
    b.pole(Mat::LAMP, d - r * 0.3, x - r * 0.34, rim - deep * 0.55, 0.05, 0.08, 0xfff1d6);
}
fn city_hall(b: &Batch, room: &Room, posts: &[Post], up: &Upper) {
    let &Room { left, right, a, z, gate, y, top, .. } = room;
    let high = top + up.tall;
    for &[d, x, r, h] in posts {
        if up.tall > 0. && d > up.loft {
            // Bright steel over the stone, up to the ceiling of the high part.
            // It is wide enough to hold the eight corners.
            b.pole(Mat::STEEL, d, x, y + (2.3 + h) / 2., r + 0.1, h - 2.3, 0xc9cdd0);
            for at in js::upto(3.2, h - 0.3, 1.2) {
                b.hoop(Mat::STEEL, d, x, y + at, r + 0.104, 0.018, 0x7b8083);
            }
        } else {
            // The heads on the paid side open like trumpets (#47017).
            let outline = [[r + 0.1, 2.3], [r + 0.12, 2.46], [r + 0.2, 2.64], [r + 0.42, 2.8], [r + 0.72, 2.9]];
            turned(b, Mat::BASE, [d, x, y], &outline, 0xdfe0dc);
        }
    }
    // White bars in squares under a dark space (#47017, #30780).
    let (u, v) = (a + 0.1, js::min(gate - 1.6, up.loft));
    b.sweep(Mat::BASE, u, v, &[P(left, top - 0.008), P(right, top - 0.008)], 0x26282a, 1., 3.2);
    let n = js::round((right - left) / 0.62);
    for i in js::range(1., n) {
        let x = left + (right - left) * i / n;
        b.sweep(Mat::PAINT, u, v, &[P(x - 0.022, top - 0.03), P(x + 0.022, top - 0.03)], 0xd5d6d1, 1., 3.2);
    }
    for d in js::upto(u + 0.3, v, 0.62) {
        b.sweep(Mat::PAINT, d - 0.022, d + 0.022, &[P(left, top - 0.028), P(right, top - 0.028)], 0xd5d6d1, 1., 3.2);
    }
    // Black stone frames the way through the gates (#34551, #30780).
    const BLACK: u32 = 0x17191b;
    b.box_(Mat::GRANITE, gate - 0.1, (left + right) / 2., top - 0.13, right - left, 0.26, 0.5, BLACK);
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.box_(Mat::GRANITE, gate - 0.6, x + s * 0.04, (y + top) / 2., 0.08, top - y, 3., BLACK);
    }
    if up.tall <= 0. {
        return;
    }
    let mid = (left + right) / 2.;
    let wide = right - left;
    for (i, d) in js::upto(up.loft + 1.7, z - 1.9, 2.7).enumerate() {
        let sides: &[f64] = if i % 2 == 0 { &[0.] } else { &[-0.34, 0.34] };
        for (j, k) in sides.iter().enumerate() {
            let x = mid + k * wide;
            let r = if i % 2 == 0 { 1.15 } else { 0.9 };
            if posts.iter().any(|p| js::sqrt(js::pow(p[0] - d, 2.) + js::pow(p[1] - x, 2.)) < p[2] + r + 0.12) {
                continue;
            }
            basket(b, d, x, high - 0.95 - ((i + j) % 3) as f64 * 0.32, high, r);
        }
    }
}

/// Gyesan: rows of brown battens hang under a black field, and black bars
/// cross bright metal by the gates (#29941).
fn battens(b: &Batch, room: &Room, posts: &[Post]) {
    let &Room { left, right, a, z, gate, top, .. } = room;
    // A column takes the place of the battens that would run into it.
    let blocked = |d: f64, x: f64, half: f64| posts.iter().any(|p| js::abs(p[1] - x) < p[2] + 0.07 && js::abs(p[0] - d) < p[2] + half);
    let wide = right - left;
    let (l, r) = (left + wide * 0.08, right - wide * 0.08);
    let bay = 4.2;
    for d in js::upto(gate + 3.4, z - bay - 1.2, bay + 0.7) {
        b.sweep(Mat::BASE, d, d + bay, &[P(l, top - 0.008), P(r, top - 0.008)], 0x191716, 1., 3.2);
        for e in [d + bay * 0.2, d + bay * 0.5, d + bay * 0.8] {
            b.box_(Mat::RUBBER, e, (l + r) / 2., top - 0.03, r - l, 0.04, 0.05, 0x1b1918);
        }
        for x in js::upto(l + 0.1, r, 0.31) {
            if !blocked(d + bay / 2., x, bay / 2.) {
                b.box_(Mat::PAINT, d + bay / 2., x, top - 0.13, 0.13, 0.15, bay, 0x7b5a45);
            }
        }
    }
    let (u, v) = (js::max(a + 0.3, gate - 6.8), gate + 2.6);
    b.sweep(Mat::STEEL, u, v, &[P(left, top - 0.01), P(right, top - 0.01)], 0xb9bcbd, 1., 3.2);
    for d in js::upto(u + 0.2, v, 0.52) {
        b.sweep(Mat::BASE, d - 0.1, d + 0.1, &[P(left, top - 0.016), P(right, top - 0.016)], 0x141414, 1., 3.2);
    }
}

/// Gyeongin National University of Education: dark ribs spread from the heads
/// of some columns below a sheet of metal (#29582).
fn spokes(b: &Batch, room: &Room, posts: &[Post]) {
    const N: f64 = 12.;
    const RIB: u32 = 0x4c4a42;
    let &Room { left, right, z, gate, top, .. } = room;
    for &[d, x, r, _] in posts.iter().filter(|p| p[0] > gate + 6.) {
        let reach = js::min(js::min(x - left, right - x) - 0.15, js::min(2.7, z - d - 0.3));
        if reach < r + 0.8 || x > (left + right) / 2. {
            continue;
        }
        let p = |i: f64, k: f64, drop: f64| {
            let [u, v] = around(i, N, k);
            b.coord(d + u, x + v, top - drop)
        };
        let (inner, middle) = (r + 0.05, (r + reach) / 2.);
        for i in js::range(0., N) {
            b.quad(Mat::STEEL, p(i + 1., inner, 0.33), p(i, inner, 0.33), p(i, reach, 0.05), p(i + 1., reach, 0.05), 0xa9a692, 1.);
            b.quad(Mat::STEEL, p(i, inner, 0.33), p(i + 1., inner, 0.33), p(i + 1., reach, 0.05), p(i, reach, 0.05), 0xa9a692, 1.);
            b.rod(Mat::PAINT, p(i, inner, 0.38), p(i, reach, 0.1), 0.04, RIB, 0.);
            b.rod(Mat::PAINT, p(i, middle, 0.24), p(i + 1., middle, 0.24), 0.03, RIB, 0.);
            b.rod(Mat::PAINT, p(i, reach, 0.1), p(i + 1., reach, 0.1), 0.04, RIB, 0.);
            // Braces cross the outer fields in turn.
            let (q, s) = if i % 2. == 0. { (i, i + 1.) } else { (i + 1., i) };
            b.rod(Mat::PAINT, p(q, middle, 0.24), p(s, reach, 0.1), 0.022, RIB, 0.);
        }
    }
}

/// Ganseogogeori: pink tiles four by four on the pale columns, and a brown
/// slatted ceiling with warm lamps by the exits (#29092).
fn pink_tiles(b: &Batch, room: &Room, posts: &[Post]) {
    const N: f64 = 16.;
    let &Room { left, right, z, y, top, gate, .. } = room;
    for (n, &[d, x, r, _]) in posts.iter().enumerate() {
        // Every third shaft is plain.
        if n % 3 == 2 {
            continue;
        }
        for row in js::range(0., 7.) {
            let h = y + 0.24 + row * 0.38;
            for i in js::range(0., N).filter(|i| (i + 2. * row) % 4. == 0.) {
                let p = |i: f64, h: f64| {
                    let [u, v] = around(i, N, r + 0.006);
                    b.coord(d + u, x + v, h)
                };
                for [f, t] in [[0.04, 0.48], [0.52, 0.96]] {
                    let m = (f + t) / 2.;
                    for [lo, hi] in [[0.006, 0.144], [0.156, 0.294]] {
                        for [f, t] in [[f, m], [m, t]] {
                            b.quad(Mat::BASE, p(i + f, h + lo), p(i + t, h + lo), p(i + t, h + hi), p(i + f, h + hi), 0xd3a694, 1.);
                        }
                    }
                }
            }
        }
    }
    louver_material(&b.kit);
    let (u, v) = (js::max(gate + 5., z - 7.5), z - 0.3);
    let mid = (left + right) / 2.;
    b.sweep(mat("panel-louver"), u, v, &[P(mid, top - 0.014), P(right - 0.1, top - 0.014)], 0x9c5230, 1.2, 4.2);
    for d in js::upto(u + 0.6, v - 0.4, 1.3) {
        for x in js::upto(mid + 0.7, right - 0.5, 1.5) {
            b.box_(Mat::LAMP, d, x, top - 0.03, 0.62, 0.02, 0.05, 0xffb066);
        }
    }
}

/// Munhak Stadium: sloping fields of glass between white ribs meet over the
/// open part of the hall (#35628).
fn skylight(b: &Batch, room: &Room, up: &Upper) {
    if up.tall <= 0. {
        return;
    }
    let &Room { left, right, z, top, .. } = room;
    let (u, v) = (up.loft + 0.02, z - 0.02);
    let mid = (left + right) / 2.;
    let half = (right - left) / 2.;
    let (foot, head) = (top + 0.3, top + up.tall - 0.12);
    // Height of the slope at a share of the way to the ridge.
    let at = |k: f64| foot + (head - foot) * k;
    let white = tint(0xe9ecea, 1.35);
    let slope = [-1., -0.78, -0.3, -0.12, 0.12, 0.3, 0.78, 1.].map(|k: f64| [mid + k * half, at(js::min(1., (1. - js::abs(k)) / 0.88))]);
    let (pane, sky) = sky_pane(&b.kit, Mat::LAMP, 0xdcebee);
    for (i, pair) in slope.windows(2).enumerate() {
        let points = [P(pair[0][0], pair[0][1]), P(pair[1][0], pair[1][1])];
        if i == 1 || i == 5 {
            b.sweep(pane, u, v, &points, sky, 1., 3.2);
        } else {
            b.sweep(Mat::BASE, u, v, &points, white, 1., 3.2);
        }
    }
    let bays = js::max(2., js::round((v - u) / 1.5));
    for i in js::range_to(0., bays) {
        let d = js::min(v - 0.07, js::max(u + 0.07, u + (v - u) * i / bays));
        let (e, f) = (d - 0.07, d + 0.07);
        for pair in slope.windows(2) {
            let ([l, g], [r, h]) = (pair[0], pair[1]);
            b.sweep(Mat::BASE, e, f, &[P(l, g - 0.32), P(r, h - 0.32)], white, 1., 3.2);
            for d in [e, f] {
                b.quad(Mat::BASE, b.coord(d, l, g - 0.32), b.coord(d, l, g), b.coord(d, r, h), b.coord(d, r, h - 0.32), white, 1.);
            }
        }
    }
    // Two bars halve the glass, and lamps shine up from the ledges.
    for s in [-1., 1.] {
        let k = 0.54;
        let (x, h) = (mid + s * k * half, at((1. - k) / 0.88));
        b.sweep(Mat::BASE, u, v, &[P(x - 0.05, h - 0.1), P(x + 0.05, h - 0.1)], white, 1., 3.2);
        let x = mid + s * (half - 0.2);
        b.box_(Mat::PAINT, (u + v) / 2., x, top + 0.14, 0.4, 0.16, v - u, 0xe4e7e5);
        b.box_(Mat::LAMP, (u + v) / 2., x - s * 0.21, top + 0.14, 0.02, 0.05, v - u - 0.4, 0xf4f7ff);
    }
}

/// The ticket office beside the gates, let into the right wall: pink marble
/// round a steel door at Ganseogogeori (#35588), white panels with a double
/// door of green glass at Munhak Stadium (#35628).
fn desk(b: &Batch, &Room { right, gate, y, top, .. }: &Room, marble: bool) {
    const NAME: &str = "Incheon information centre";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 128., |p, w, h| {
            p.set_fill_style(css("#39424f"));
            p.fill_rect(0., 0., w, h);
            let ink = css("#f4f5f3");
            p.set_stroke_style(css("#5b9bd0"));
            p.set_line_width(7.);
            p.begin_path();
            p.arc(74., h / 2., 34., 0., PI * 2.);
            p.stroke();
            p.set_fill_style(ink);
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.set_font(seoul(700, 50.));
            p.fill_text("i", 74., h / 2. + 2., None);
            p.set_font(seoul(700, 74.));
            p.fill_text("고객안내센터", 350., h / 2. + 2., Some(440.));
            p.fill_rect(594., 30., 4., 68.);
            p.set_font(seoul(500, 48.));
            p.fill_text("Information Center", 804., h / 2. + 2., Some(390.));
        });
        b.kit.sign(NAME, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    let (u, v) = (gate - 1.9, gate + 4.5);
    let (mid, long) = ((u + v) / 2., v - u);
    // Everything lies on this face; `out` counts towards the hall.
    const DEEP: f64 = 0.12;
    let face = right - DEEP;
    let part = |key: Mat, d: f64, h: f64, out: f64, tall: f64, l: f64, c: Color| b.box_(key, d, face - out / 2., y + h, out, tall, l, c);
    let (skin, shade) = if marble { (Mat::GRANITE, stone(0xcda292, 14.)) } else { (Mat::BASE, tint(0xe4e8e6, 1.25)) };
    b.box_(skin, mid, right - DEEP / 2., (y + top) / 2., DEEP, top - y, long, shade);
    part(Mat::RUBBER, mid, 0.07, 0.012, 0.14, long, color(0x26282a));
    for h in [0.86, 1.62, 2.38] {
        part(Mat::BASE, mid, h, 0.004, 0.012, long, color(0x7f8180));
    }
    for d in js::upto(u + 1.07, v - 0.3, 1.07) {
        part(Mat::BASE, d, (top - y) / 2., 0.004, top - y, 0.01, color(0x7f8180));
    }
    let door = gate - 0.7;
    if marble {
        part(Mat::STEEL, door, 1.09, 0.05, 2.18, 1.1, color(0xb4b8ba));
        part(Mat::PAINT, door, 1.06, 0.06, 1.96, 0.9, tint(0xaebfc6, 1.3));
        part(Mat::RUBBER, door + 0.36, 1.05, 0.11, 0.34, 0.03, color(0x8c9092));
        // Dark grey veins run slantwise over the slabs.
        for (i, d) in js::upto(u + 0.5, v - 0.5, 0.86).enumerate() {
            if js::abs(d - door) < 0.95 {
                continue;
            }
            let h = y + 0.5 + (i * 7 % 5) as f64 * 0.36;
            let p = |o: f64, k: f64| b.coord(d + o, face - 0.003, h + k);
            b.quad(Mat::BASE, p(-0.36, 0.), p(-0.28, -0.03), p(0.4, 0.34), p(0.3, 0.37), 0xa58d86, 1.);
        }
    } else {
        part(Mat::STEEL, door, 1.12, 0.05, 2.24, 1.86, color(0xb4b8ba));
        for k in [-1., 1.] {
            part(Mat::PAINT, door + k * 0.445, 1.1, 0.06, 2.12, 0.86, tint(0x74aaa0, 1.25));
            part(Mat::RUBBER, door + k * 0.12, 1.1, 0.12, 0.6, 0.03, color(0xc3c7c8));
        }
    }
    // The window for enquiries, with a ledge of stone.
    let window = gate + 2.5;
    part(Mat::STEEL, window, 1.62, 0.04, 1.16, 2.5, color(0xb4b8ba));
    part(Mat::LIGHT, window, 1.62, 0.05, 1.04, 2.38, tint(0xbfd4d3, 0.8));
    part(Mat::GRANITE, window, 1., 0.32, 0.06, 2.6, color(0x3c3a39));
    for k in [-0.6, 0.6] {
        part(Mat::STEEL, window + k, 1.62, 0.06, 1.04, 0.04, color(0xb4b8ba));
    }
    let sign = gate + 0.6;
    b.box_(Mat::RUBBER, sign, face - 0.05, y + 2.5, 0.1, 0.44, 3.3, 0x2b323c);
    b.face(key, sign, face - 0.106, y + 2.5, 3.2, 0.4, -HALF, WHITE, 0.);
}

/// Geomdan Sageori and Seokbawi Market: the machines stand in a white wall
/// with a dark sill (#18891, #40619).
fn recess(b: &Batch, &Room { left, z, y, top, .. }: &Room, [u, v]: [f64; 2]) {
    let (u, v) = (u - 0.3, v + 0.3);
    if v > z - 0.4 || v - u < 1.5 {
        return;
    }
    let white = tint(0xe6e6e2, 1.2);
    let (d, l) = ((u + v) / 2., v - u);
    const DEEP: f64 = 0.86;
    let slab = |low: f64, high: f64, deep: f64, l: f64, d: f64| {
        b.box_(Mat::BASE, d, left + deep / 2., y + (low + high) / 2., deep, high - low, l, white);
    };
    slab(0.12, 0.6, DEEP, l, d);
    slab(1.9, top - y, DEEP, l, d);
    for d in [u + 0.14, v - 0.14] {
        slab(0.6, 1.9, DEEP, 0.28, d);
    }
    b.box_(Mat::GRANITE, d, left + DEEP / 2. - 0.01, y + 0.06, DEEP - 0.02, 0.12, l - 0.02, 0x242627);
    b.box_(Mat::GRANITE, d, left + DEEP / 2. + 0.03, y + 0.625, DEEP + 0.06, 0.05, l, 0x2b2d2f);
    b.box_(Mat::LAMP, d, left + DEEP - 0.08, y + 1.885, 0.05, 0.02, l - 0.7, 0xeef4ff);
    let n = js::round(l / 1.2);
    for i in js::range(1., n) {
        b.box_(Mat::BASE, u + l * i / n, left + DEEP + 0.002, y + 0.36, 0.006, 0.48, 0.01, 0x7d8081);
        b.box_(Mat::BASE, u + l * i / n, left + DEEP + 0.002, (y + 1.9 + top) / 2., 0.006, top - y - 1.9, 0.01, 0x7d8081);
    }
}

/// Incheon City Hall on Line 2: ribbed steel heads on the red columns, which
/// stand on squares of black stone (#27396, #27826).
fn red_columns(b: &Batch, &Room { y, .. }: &Room, posts: &[Post]) {
    for &[d, x, r, h] in posts {
        b.pole(Mat::STEEL, d, x, y + (2.58 + h) / 2., r + 0.02, h - 2.58, 0xb9bdbf);
        for i in js::range(0., 28.) {
            let [u, v] = around(i, 28., r + 0.03);
            b.pole(Mat::STEEL, d + u, x + v, y + (2.6 + h) / 2., 0.028, h - 2.6, 0xd3d6d7);
        }
        for at in [2.58, h - 0.05] {
            b.hoop(Mat::STEEL, d, x, y + at, r + 0.07, 0.05, 0xc3c6c8);
        }
        b.box_(Mat::GRANITE, d, x, y + 0.004, r * 2. + 0.5, 0.008, r * 2. + 0.5, 0x2a2b2d);
    }
}

pub fn incheon_hall(b: &Batch, station: (&str, &str), room: &Room, posts: &[Post], up: &Upper) {
    match station {
        ("Ka", "I114") => battens(b, room, posts),
        ("Ka", "I115") => spokes(b, room, posts),
        ("Ka", "I123") => {
            pink_tiles(b, room, posts);
            desk(b, room, true);
        }
        ("Ka", "I124") => city_hall(b, room, posts, up),
        ("Ka", "I127") => {
            skylight(b, room, up);
            desk(b, room, false);
        }
        ("Kb", "I203" | "I220") => recess(b, room, up.machines),
        ("Kb", "I221") => red_columns(b, room, posts),
        _ => {}
    }
}
