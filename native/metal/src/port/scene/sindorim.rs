//! src/scene/sindorim.ts
use crate::scene::open_concrete;
use super::platform_details::platform_details;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::track_boards::hang_boards_of;
use crate::scene::geometry::{Batch, HALF, P, PI, WHITE};
use crate::scene::guro_yard::{guro_layout, guro_up};
use crate::scene::open_station::Apron;
use crate::scene::props::placing::platform::{Column, Columns, machine_row_along, shop_at, tiled_end};
use crate::scene::signs::Signs;
use crate::scene::stations::platform_backs::passing_rails;

const ROOF_DECK: Mat = mat("roof-deck");
const PAVING_OPEN: Mat = mat("paving-open");

const HALF_LENGTH: f64 = 105.;
const METAL: u32 = 0xadb5bb;
const STEEL: u32 = 0x68727a;
const STONE: u32 = 0xbbbbb5;
const NAVY: u32 = 0x25498c;
// OSM ways 315166232, 315166263, 315166262 and 624851874. The latter
// two share an edge. Road 1 runs BETWEEN the two single-faced platforms.
// Use the actual player-relative offsets, including the express variants.
pub fn sindorim_aprons(c: &Course, st: &Platform) -> Vec<Apron> {
    let p = guro_layout(c, st.d).unwrap().positions;
    let s = c.dir;
    let e = st.edge;
    let span = |a: f64, b: f64, fence: f64| Apron { left: js::min(a, b), right: js::max(a, b), fence };
    vec![
        span(p[0] + s * e, p[0] + s * 13.18, s),
        span(p[0] - s * (e + 0.23), p[2] + s * e, s),
        span(p[4] - s * e, p[7] + s * e, 0.),
    ]
}

// The two older slabs continue east under the roads toward Yeongdeungpo.
// Beyond the closures there are no service doors or passenger canopies.
// Esri World Imagery z18/223471–2/101568. Endpoints and widths estimated.
fn ends(b: &Batch, st: &Platform, p: &Apron, i: f64, f: f64) {
    let s = b.course.dir;
    let mid = (p.left + p.right) / 2.;
    let w = p.right - p.left;
    for end in [-1., 1.] {
        let d = st.d + end * s * HALF_LENGTH;
        b.box_(Mat::CEMENT, d, mid, (f - 0.41) / 2., w, f + 0.41, 0.16, 0x797b78);
        if tiled_end(b, d, [p.left, p.right], f) {
            continue;
        }
        for h in [0.19, 0.71, 1.21] {
            b.box_(Mat::STEEL, d, mid, f + h, w, 0.055, 0.063, METAL);
        }
        for j in (0..=8).map(f64::from) {
            b.box_(Mat::STEEL, d, mid + (w - 0.12) * (j / 8. - 0.5), f + 0.62, 0.068, 1.24, 0.066, STEEL);
        }
    }
    if i == 0. {
        // Platform 1 overhangs the northern retaining wall of the track bed.
        let outside = (if s > 0. { p.right } else { p.left }) - s * 0.16;
        b.sweep(
            Mat::CEMENT,
            st.d - HALF_LENGTH,
            st.d + HALF_LENGTH,
            &[P(outside, -6.1), P(outside, 0.3), P(outside - s * 0.31, 0.3), P(outside - s * 0.31, -6.1)],
            0x979998,
            2.,
            3.2,
        );
        for d in [st.d - HALF_LENGTH, st.d + HALF_LENGTH] {
            b.box_(Mat::CEMENT, d, mid, -3.245, w, 5.69, 0.16, 0x797b78);
        }
        for t in js::through(-100., 100., 10.) {
            b.box_(Mat::CEMENT, st.d + t, mid, -1.27, w, 1.81, 0.77, 0x888988);
        }
        return;
    }
    let a = st.d - HALF_LENGTH * s;
    let z = st.d - 231. * s;
    let l = p.left + 0.33;
    let r = p.right - 0.33;
    b.sweep(
        Mat::CEMENT,
        js::min(a, z),
        js::max(a, z),
        &[P(l, -0.47), P(l, f - 0.14), P(r, f - 0.14), P(r, -0.47)],
        0x84857f,
        2.3,
        3.2,
    );
    for j in (1..=6).map(f64::from) {
        let d = a - s * j * 18.;
        for x in [l + 0.22, r - 0.22] {
            b.box_(Mat::CEMENT, d, x, f + 0.035, 0.24, 0.35, 0.28, 0x979790);
        }
    }
    b.box_(Mat::CEMENT, z, mid, (f - 0.55) / 2., r - l, f + 0.27, 0.13, 0x787977);
}

// Platform 1 has a glazed wall behind it. The old island facing it keeps
// hooped rails with yellow and blue boards above them (#20102, 2026-08).
// Incheon -> Yeoncheon, 52:50–53:05.
// https://www.youtube.com/watch?v=vVKWyFbRGKY&t=3170s
fn back_wall(b: &Batch, st: &Platform, p: &Apron, i: f64, f: f64) {
    if p.fence == 0. {
        return;
    }
    let a = st.d - HALF_LENGTH;
    let z = st.d + HALF_LENGTH;
    let s = p.fence;
    let x = (if s > 0. { p.right } else { p.left }) - s * 0.095;
    if i != 0. {
        passing_rails(b, x - s * 0.72, s, a, z, f, false);
        for j in js::range(0., 56.) {
            b.box_(Mat::PAINT, a + 1.9 + 3.68 * j, x - s * 0.02, f + 1.4, 0.045, 0.42, 3.6, if j % 3. == 1. { NAVY } else { 0xc9b25e });
        }
        return;
    }
    b.sweep(
        Mat::BASE,
        a,
        z,
        &[P(x - s * 0.07, f), P(x - s * 0.07, f + 1.28), P(x + s * 0.07, f + 1.28), P(x + s * 0.07, f)],
        0x838b92,
        1.,
        3.2,
    );
    let height = 3.23;
    b.sweep(Mat::GLASS, a, z, &[P(x, f + 1.28), P(x, f + height)], 0x89aeb6, 1., 3.2);
    for h in [1.28, height] {
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[P(x - 0.09, f + h), P(x - 0.08, f + h + 0.08), P(x + 0.09, f + h + 0.08), P(x + 0.09, f + h)],
            METAL,
            1.,
            3.2,
        );
    }
    for j in js::range(0., 84.) {
        b.box_(Mat::STEEL, a + 2.5 * j, x, f + height / 2., 0.19, height, 0.071, METAL);
    }
    // White service rooms and a shop stand against this wall (#2180, #23868).
    let web = crate::material::WEB_LOOK;
    if !web {
        crate::scene::stations::k1s_survey::sindorim(b, [st.d, b.course.dir], x, s, f, HALF_LENGTH);
    }
    for (u, v, shop) in [(24., 38., false), (41., 47., true), (-74., -60., false), (-57., -51., true)].into_iter().filter(|_| web) {
        let d = st.d + b.course.dir * ((u + v) / 2.);
        let q = x - s * 1.12;
        let l = v - u;
        b.box_(Mat::BASE, d, q, f + 1.36, 2., 2.72, l, if shop { 0x8fa694 } else { 0xdcdad2 });
        let (y, h, band) = if shop { (2.4, 0.6, 0xc9703a) } else { (0.09, 0.18, 0x4b4d4e) };
        b.box_(Mat::BASE, d, q - s * 1.01, f + y, 0.03, h, l - 0.02, band);
        if shop {
            b.box_(Mat::GLASS, d, q - s * 1.01, f + 1.12, 0.03, 1.75, l - 0.9, 0xa9bfc0);
        } else {
            for o in [-1., 1.] {
                b.box_(Mat::STEEL, d + o * l * 0.23, q - s * 1.01, f + 1.05, 0.03, 2.1, 0.95, 0xb9bab5);
            }
        }
    }
}

// One ascending stair and a glazed lift core per platform. Keep the roof
// and the bridge slab open above the stairs.
fn access(b: &Batch, st: &Platform, x: f64, f: f64, labels: &Signs) {
    let s = b.course.dir;
    let at = |t: f64| st.d + t * s;
    let start = -24.;
    let length = 15.;
    let rise = 8.32 - f;
    #[cfg(test)]
    crate::scene::props::placing::platform::clear::flight([at(start), at(start + length)], x, 1.28 + 0.33 / 2.);
    for j in (0..44).map(f64::from) {
        let h = rise * (j + 1.) / 44.;
        let d = at(start + (j + 0.5) * length / 44.);
        b.box_(Mat::CEMENT, d, x, f + h * 0.5, 2.72, h, length / 44. + 0.002, STONE);
        b.box_(Mat::STEEL, d - s * 0.14, x, f + h, 2.72, 0.025, 0.068, STEEL);
    }
    for o in [-1., 1.] {
        let q = x + o * 1.39;
        for y in [0.28, 0.96] {
            b.rod(Mat::STEEL, b.coord(at(start), q, f + y), b.coord(at(start + length), q, 8.32 + y), 0.043, METAL, 0.);
        }
        for j in (0..=14).map(f64::from) {
            b.box_(Mat::STEEL, at(start + length * j / 14.), q, f + 0.51 + rise * j / 14., 0.051, 1.01, 0.05, STEEL);
        }
        b.box_(Mat::STEEL, at(start - 1.), x + o * 0.89, 4.13, 0.043, 1.04, 0.043, METAL);
        b.box_(Mat::STEEL, at(1.6), x + o * 1.23, 4.78, 0.132, 7.16, 2.45, METAL);
    }
    b.box_(Mat::RUBBER, at(start - 1.), x, f + 2.38, 2.64, 0.63, 0.13, 0x192537);
    b.face(labels.exit, at(start - 1.08), x, f + 2.38, 2.55, 0.58, if s > 0. { 0. } else { PI }, WHITE, 0.);
    b.box_(Mat::BUMPS, at(start - 1.28), x, f + 0.0105, 2.76, 0.031, 0.33, WHITE);
    b.box_(Mat::GLASS, at(1.6), x, 4.78, 2.35, 7.16, 2.36, 0x73939f);
    for o in [-1., 1.] {
        b.box_(Mat::STEEL, at(2.82), x + o * 0.54, f + 1.06, 1.065, 2.12, 0.052, 0x878e93);
        for h in [2.23, 4.08, 5.86] {
            b.box_(Mat::BASE, at(1.6), x, f + h, 2.48, 0.087, 2.52, STEEL);
        }
    }
}

// The main roof is a turquoise space frame under ribbed sheets, with a strip
// of skylights along the ridge and rows of round posts near the edges (#2180,
// #23868, #52927–9, #19174, #27559). The Yeongdeungpo ends of both islands
// have plain wings on blue box posts (#19173, #30324, #26680). Sizes are read
// against the 2.1 m doors, and the change between the two is estimated.
const DECK: u32 = 0x6c8a92;
const CHORD: f64 = 4.52;
const CHANGE: f64 = -46.;
/// The roof over one platform. `t` runs from the stop towards the terminus.
struct Roof<'a> {
    b: &'a Batch,
    cyan: u32,
    x: f64,
    /// From the centre to the eaves.
    edge: f64,
    d: f64,
    dir: f64,
}
impl Roof<'_> {
    fn at(&self, t: f64) -> f64 {
        self.d + t * self.dir
    }
    fn span(&self, u: f64, v: f64) -> [f64; 2] {
        [js::min(self.at(u), self.at(v)), js::max(self.at(u), self.at(v))]
    }
    /// Stairs rise through the frame, and the lift beside them.
    fn open(t: f64, q: f64) -> bool {
        t > -24. && t < 4.4 && js::abs(q) < 1.75
    }
    fn space_frame(&self, u: f64, v: f64) {
        let &Self { b, cyan, x, edge: e, .. } = self;
        let [a, z] = self.span(u, v);
        let rim = e - 0.5;
        let top = |q: f64| 6.12 - 0.52 * js::abs(q) / e;
        for o in [-1., 1.] {
            b.sweep(ROOF_DECK, a, z, &[P(x + o * 0.62, top(0.62) + 0.04), P(x + o * e, top(e) + 0.04)], DECK, 0.8, 8.);
            b.sweep(
                open_concrete::roof(b),
                a,
                z,
                &[P(x + o * 0.62, top(0.62) + 0.13), P(x + o * e, top(e) + 0.13), P(x + o * e, top(e) - 0.1)],
                0x868b9b,
                2.,
                3.2,
            );
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(x + o * 0.62, top(0.62) - 0.05), P(x + o * 0.62, top(0.62) + 0.22), P(x + o * 0.7, top(0.7) + 0.22)],
                METAL,
                1.,
                3.2,
            );
        }
        b.sweep(Mat::GLASS, a, z, &[P(x - 0.66, top(0.62) + 0.18), P(x, top(0.) + 0.24), P(x + 0.66, top(0.62) + 0.18)], 0xdfeae8, 1., 3.2);
        let bays = 5.;
        let cell = 2. * rim / bays;
        let n = js::round((v - u) / 2.5);
        let pitch = (v - u) / n;
        let node = |i: f64, j: f64| b.coord(self.at(u + i * pitch), x - rim + j * cell, CHORD);
        let middle = |j: f64| (j + 0.5) * cell - rim;
        let apex = |i: f64, j: f64| b.coord(self.at(u + (i + 0.5) * pitch), x + middle(j), top(middle(j)) - 0.05);
        for j in js::range(0., bays) {
            let q = middle(j);
            self.tube(a, z, x + q, top(q) - 0.05, 0.034, 8.);
        }
        for i in js::range(0., n) {
            for j in js::range_to(0., bays) {
                if !Self::open(u + (i + 0.5) * pitch, j * cell - rim) {
                    b.rod(Mat::PAINT, node(i, j), node(i + 1., j), 0.036, cyan, 0.072);
                }
            }
        }
        for i in js::range_to(0., n) {
            for j in js::range(0., bays) {
                let q = middle(j);
                if !Self::open(u + i * pitch, q) {
                    b.rod(Mat::PAINT, node(i, j), node(i, j + 1.), 0.032, cyan, 0.064);
                }
                if i == n || Self::open(u + (i + 0.5) * pitch, q) {
                    continue;
                }
                for [k, l] in [[i, j], [i + 1., j], [i, j + 1.], [i + 1., j + 1.]] {
                    b.rod(Mat::PAINT, node(k, l), apex(i, j), 0.026, cyan, 0.052);
                }
            }
        }
    }
    /// A square bar along the platform, 2r wide.
    fn tube(&self, a: f64, z: f64, x: f64, y: f64, r: f64, step: f64) {
        let line = [P(x - r, y - r), P(x - r, y + r), P(x + r, y + r), P(x + r, y - r), P(x - r, y - r)];
        self.b.sweep(Mat::PAINT, a, z, &line, self.cyan, 1., step);
    }
    fn wings(&self, u: f64, v: f64) {
        let &Self { b, cyan, x, edge: e, .. } = self;
        let [a, z] = self.span(u, v);
        let low = 4.78;
        let high = 5.5;
        let y = |q: f64| low + (high - low) * q / e;
        for o in [-1., 1.] {
            b.sweep(ROOF_DECK, a, z, &[P(x, low + 0.2), P(x + o * e, high + 0.2)], DECK, 0.8, 8.);
            b.sweep(open_concrete::roof(b), a, z, &[P(x, low + 0.3), P(x + o * e, high + 0.3), P(x + o * e, high - 0.02)], 0x5d8794, 2., 3.2);
            for q in [1.7, 3.2, e - 0.12] {
                let l = x + o * q;
                let line = [P(l - 0.05, y(q) + 0.2), P(l - 0.05, y(q) + 0.07), P(l + 0.05, y(q) + 0.07), P(l + 0.05, y(q) + 0.2)];
                b.sweep(Mat::PAINT, a, z, &line, cyan, 1., 8.);
            }
        }
        let ridge = [P(x - 0.16, low + 0.2), P(x - 0.16, low - 0.24), P(x + 0.16, low - 0.24), P(x + 0.16, low + 0.2)];
        b.sweep(Mat::PAINT, a, z, &ridge, cyan, 1., 8.);
        let n = js::round((v - u) / 3.2);
        for i in js::range_to(0., n) {
            for o in [-1., 1.] {
                let d = self.at(u + 0.12 + (v - u - 0.24) * i / n);
                b.rod(Mat::PAINT, b.coord(d, x, low - 0.02), b.coord(d, x + o * (e - 0.05), high + 0.1), 0.065, cyan, 0.2);
            }
        }
    }
}

fn canopy(b: &Batch, st: &Platform, p: &Apron, near: &dyn Fn(f64) -> bool, f: f64, labels: &Signs, bench: &dyn Fn(f64, f64, f64)) {
    let cyan = platform_details(&b.course.line.code, &st.stop.code, 0.).ceiling.unwrap_or(0x4f939c);
    let s = b.course.dir;
    let x = (p.left + p.right) / 2.;
    let w = p.right - p.left;
    let first = w > 11.;
    let active = js::min(js::abs(p.left - st.edge), js::abs(p.right + st.edge)) < 0.01;
    let e = w / 2. + 0.21;
    let roof = Roof { b, cyan, x, edge: e, d: st.d, dir: s };
    let at = |t: f64| st.d + t * s;
    let from = if first { -HALF_LENGTH } else { CHANGE };
    if !first {
        roof.wings(-HALF_LENGTH, CHANGE);
    }
    // The sheets stop on both sides of the stairwell. The frame carries on.
    roof.space_frame(from, -22.);
    roof.space_frame(-7.6, HALF_LENGTH);
    let d0 = at(-14.8);
    for o in [-1., 1.] {
        let l = x + o * 1.75;
        let r = x + o * e;
        b.sweep(open_concrete::roof(b), d0 - 7.2, d0 + 7.2, &[P(l, 6.), P(l, 6.12), P(r, 5.73), P(r, 5.6), P(l, 6.)], 0x868b9b, 1., 3.2);
        b.sweep(ROOF_DECK, d0 - 7.2, d0 + 7.2, &[P(l, 5.99), P(r, 5.59)], DECK, 0.8, 8.);
        for [q, y] in [[1.85, CHORD], [e - 0.5, CHORD], [1.85, 5.9], [e - 0.3, 5.55]] {
            roof.tube(d0 - 7.2, d0 + 7.2, x + o * q, y, 0.04, 3.2);
        }
        for j in js::range_to(0., 4.) {
            let d = d0 - 7. + 3.5 * j;
            b.rod(Mat::PAINT, b.coord(d, x + o * 1.85, CHORD), b.coord(d, x + o * (e - 0.5), CHORD), 0.032, cyan, 0.064);
            if j < 4. {
                b.rod(Mat::PAINT, b.coord(d, x + o * 1.85, CHORD), b.coord(d + 1.75, x + o * (e - 0.3), 5.5), 0.028, cyan, 0.056);
            }
        }
        // Lamps run along both edges, above the door heads (#20102, #30324).
        let lamp = x + o * (w / 2. - 1.21);
        let tray = [P(lamp - 0.09, CHORD - 0.12), P(lamp - 0.09, CHORD - 0.2), P(lamp + 0.09, CHORD - 0.2), P(lamp + 0.09, CHORD - 0.12)];
        b.sweep(Mat::BASE, st.d - HALF_LENGTH, st.d + HALF_LENGTH, &tray, 0xb5b9b8, 1., 3.2);
        for d in js::upto(st.d - HALF_LENGTH + 1.42, st.d + HALF_LENGTH, 2.91) {
            b.box_(Mat::LAMP, d, lamp, CHORD - 0.23, 0.13, 0.047, 2.6, 0xe5ebf2);
        }
    }
    // Round posts stand in two rows, 2.4 m from the edges.
    let mut clear = Columns::new(b, &st.stop.code, st.d);
    for t in js::upto(from + 4., HALF_LENGTH - 1., 12.) {
        if js::abs(t + 30.) < 1.4 || js::abs(t - 9.) < 1.4 {
            continue;
        }
        for o in [-1., 1.] {
            let plain = first && !crate::material::WEB_LOOK;
            if plain && o == p.fence {
                continue;
            }
            let d = at(t);
            let q = x + o * (w / 2. - 2.4);
            b.pole(Mat::PAINT, d, q, (f + CHORD) / 2., 0.19, CHORD - f, if plain { 0x35a2c8 } else { 0x63aeb0 });
            if !plain {
                b.pole(Mat::PAINT, d, q, f + 1.5, 0.197, 0.3, 0xc9682f);
                b.pole(Mat::PAINT, d, q, f + 1.2, 0.197, 0.3, 0x2f5f8f);
            }
            if o == 1. {
                clear.add(Column { d, x: q, r: 0.2, floor: f });
            }
            b.box_(Mat::CEMENT, d, q, f + 0.1, 0.56, 0.2, 0.56, 0x7d7c78);
            for k in [-1., 1.] {
                b.face(labels.pole, d, q + k * 0.205, f + 2.15, 0.3, 0.82, k * HALF, WHITE, 0.);
            }
        }
    }
    if !first {
        for t in js::upto(-HALF_LENGTH + 5., CHANGE, 9.6) {
            let d = at(t);
            b.box_(Mat::PAINT, d, x, (f + 4.6) / 2., 0.42, 4.6 - f, 0.62, cyan);
            b.box_(Mat::PAINT, d, x, f + 1.05, 0.45, 2.1, 0.65, 0x2c5f86);
            for k in [-1., 1.] {
                b.face(labels.pole, d, x + k * 0.235, f + 1.62, 0.34, 0.454, k * HALF, WHITE, 0.);
            }
        }
    }
    // Platform 1 has two from the stairs to the Guro end, some 2 and 33 m past the
    // middle, by the pace of a walk along it on film (51239 to 51279). The other half
    // and the other platforms keep the common distance.
    let rows: &[f64] = if first { &[-93., -57., 2., 33.] } else { &[-93., -57., 15., 51., 87.] };
    for &t in rows {
        hang_boards_of(b, st, labels, at(t), [p.left, p.right, p.fence], f, &|_| 4.65, 0., near);
    }
    for t in js::upto(-102., 102., 6.) {
        if t >= -30. && t <= 3. {
            continue;
        }
        let m = at(t + 3.);
        if t == 30. {
            machine_row_along(b, &st.stop.code, m, x, if p.fence == 0. { s } else { -p.fence }, f, s);
        }
        // The shop is taller than the undersides of the boards, so it takes the
        // place of a seat, midway between the posts.
        if t == 24. && !first && shop_at(b, &st.stop.code, at(28.), x, f) {
            continue;
        }
        if t % 18. == 0. {
            b.box_(Mat::STEEL, m, x, f + 2.68, 0.12, 0.876, 2.51, super::stations::korail_boards::RIM);
            for o in [-1., 1.] {
                b.box_(Mat::STEEL, m + o * 0.9, x, 4.13, 0.05, 1.32, 0.05, METAL);
                b.face(labels.name_for(o == st.side), m, x + o * 0.066, f + 2.68, 2.4, 0.8, o * HALF, WHITE, 0.);
            }
        } else if (t + 108.) % 18. == 6. {
            bench(m, x, js::or(p.fence, s));
        } else if active && !rows.contains(&(t + 3.)) {
            let q = x - st.side * 1.67;
            b.box_(Mat::RUBBER, m, q, f + 2.55, 2.44, 0.55, 0.17, 0x202426);
            for o in [-1., 1.] {
                b.face(
                    labels.platform,
                    m + o * 0.089,
                    q,
                    f + 2.55,
                    2.34,
                    0.475,
                    if o > 0. { PI } else { 0. },
                    WHITE,
                    0.,
                );
                b.box_(Mat::STEEL, m, q + o * 0.78, 4.1, 0.045, 1.1, 0.045, STEEL);
            }
        }
    }
    // Both islands are laid with green tiles between grey borders (#30324,
    // #30326, #3249). Platform 1 is plain grey (#2180).
    if !first {
        let line = [P(p.left + 1.3, f + 0.005), P(p.right - 1.3, f + 0.005)];
        b.sweep(PAVING_OPEN, st.d - HALF_LENGTH + 0.2, st.d + HALF_LENGTH - 0.2, &line, 0x97a69f, 2.12, 3.2);
    }
}

// OSM 553675216. The glazed concourse spans all six roads. Its short
// elliptical upper volume and the longitudinal entrance on the southeast
// side are estimated from the aerial image and cab footage.
fn concourse(b: &Batch, st: &Platform, aprons: &[Apron], f: f64) {
    let s = b.course.dir;
    let at = |t: f64| st.d + t * s;
    let p = guro_layout(&b.course, st.d).unwrap().positions;
    let north = p[0] + s * 14.;
    let south = p[10] - s * 9.4;
    let x = (north + south) / 2.;
    let w = js::abs(south - north);
    let d = at(-9.5);
    let slab = |u: f64, v: f64, l: f64, r: f64| {
        b.box_(Mat::CEMENT, at((u + v) / 2.), (l + r) / 2., 7.89, js::abs(r - l), 0.86, v - u, STONE);
    };
    slab(-35., -24., north, south);
    slab(-8., 16., north, south);
    let mut last = north;
    for Apron { left, right, .. } in aprons {
        let m = (left + right) / 2.;
        slab(-24., -8., last, m + s * 1.59);
        last = m - s * 1.59;
        for t in [-30., 9.] {
            for o in [-1., 1.] {
                let q = m + o * 2.29;
                b.pole(Mat::BASE, at(t), q, (f + 7.46) / 2., 0.52, 7.46 - f, 0xdcdddb);
                for h in js::upto(1.4, 5.6, 1.4) {
                    b.pole(Mat::BASE, at(t), q, f + h, 0.523, 0.02, 0x85898b);
                }
                b.pole(Mat::BASE, at(t), q, f + 0.08, 0.54, 0.16, 0x2d2f31);
            }
        }
    }
    slab(-24., -8., last, south);
    for t in [-34., -28., -6., 1., 8., 15.] {
        b.box_(Mat::STEEL, at(t), x, 7.27, w, 0.38, 0.45, STEEL);
    }
    b.box_(Mat::BASE, d, x, 13.44, w + 0.86, 0.52, 51.88, 0xbab9b2);
    for o in [-1., 1.] {
        let end = at(-9.5 + 25.5 * o);
        let out = s * o;
        b.box_(Mat::STEEL, end, x, 10.8, w, 4.98, 0.19, 0x446475);
        b.box_(Mat::GLASS, end + out * 0.14, x, 11.13, w, 3.87, 0.047, 0x799dad);
        b.box_(Mat::BASE, end + out * 0.18, x, 8.8, w, 0.96, 0.24, METAL);
        for h in [9.23, 12.99] {
            b.box_(Mat::STEEL, end + out * 0.22, x, h, w, 0.114, 0.15, METAL);
        }
        // Project the main bay fins and sun shelf out to the roof drip line.
        b.box_(Mat::PAINT, end + out * 0.31, x, 8.64, w, 0.22, 0.04, NAVY);
        b.box_(Mat::STEEL, end + out * 0.32, x, 11.74, w, 0.094, 0.24, STONE);
        for j in (0..=40).map(f64::from) {
            let main = j % 5. == 0.;
            let q = x + w * (j / 40. - 0.5);
            if main {
                b.box_(Mat::STEEL, end + out * 0.29, q, 11.11, 0.25, 3.83, 0.29, METAL);
            } else {
                b.box_(Mat::STEEL, end + out * 0.24, q, 11.11, 0.115, 3.83, 0.16, METAL);
            }
        }
        let side = x + o * w / 2.;
        b.box_(Mat::STEEL, d, side, 10.72, 0.32, 4.8, 51., 0x476777);
        for j in js::through(-24., 24., 2.) {
            b.box_(Mat::PAINT, d + j, side + o * 0.2, 10.72, 0.24, 4.93, 0.12, METAL);
        }
        b.box_(Mat::CEMENT, d, side, 3.28, 0.73, 8.44, 51., 0x9e9e99);
    }
    // An elliptical clerestory over the northern half of the concourse.
    let lantern = north - 11.7 * s;
    for j in (0..28).map(f64::from) {
        let a = j * PI / 14.;
        let z = (j + 1.) * PI / 14.;
        let point = |v: f64, y: f64| b.coord(d + 10.7 * js::sin(v), lantern + 13.1 * js::cos(v), y);
        b.rod(Mat::STEEL, point(a, 14.46), point(z, 14.46), 0.78, 0x647989, 0.227);
        b.rod(Mat::BASE, point(a, 15.23), point(z, 15.23), 0.14, STONE, 0.38);
        b.rod(Mat::STEEL, point(a, 13.65), point(a, 15.22), 0.085, METAL, 0.);
    }
    for i in (-24..=24).map(f64::from) {
        let span = 21.4 * js::sqrt(1. - js::pow(i / 24.5, 2.));
        b.box_(Mat::BASE, d, lantern + i * 0.535, 15.24, 0.545, 0.21, span, 0xcac9c0);
    }
    let wing = south + 4. * s;
    b.box_(Mat::BASE, at(34.), wing, 9.81, 7.93, 4.71, 36., 0x66808c);
    b.box_(Mat::CEMENT, at(34.), wing, 12.35, 8.33, 0.38, 36.37, STONE);
    // Continue the concourse sill and stripe along the entrance gallery.
    b.box_(Mat::BASE, at(34.), wing, 8.42, 8.01, 1.76, 36.04, METAL);
    b.box_(Mat::PAINT, at(34.), wing, 8.64, 8.03, 0.22, 36.08, NAVY);
    b.box_(Mat::STEEL, at(34.), wing, 11.74, 8.13, 0.114, 36.04, METAL);
    for i in js::through(17., 52., 2.) {
        b.box_(Mat::STEEL, at(i), wing, 9.82, 8.07, 4.71, 0.15, METAL);
    }
    for t in [21., 34., 49.] {
        b.box_(Mat::CEMENT, at(t), wing, 3.19, 1.12, 8.54, 1.19, STONE);
    }
}

pub fn sindorim_station(
    b: &Batch,
    st: &Platform,
    aprons: &[Apron],
    labels: &Signs,
    f: f64,
    _gap: f64,
    bench: &dyn Fn(f64, f64, f64),
) {
    for (i, p) in aprons.iter().enumerate() {
        let i = i as f64;
        ends(b, st, p, i, f);
        back_wall(b, st, p, i, f);
        access(b, st, (p.left + p.right) / 2., f, labels);
        // The road of the lower number lies on the side of platform 1.
        let near = |way: f64| {
            let road = match i as usize {
                0 => 0,
                1 => 2,
                _ if way == b.course.dir => 4,
                _ => 7,
            };
            guro_up(road) == (b.course.dir < 0.)
        };
        canopy(b, st, p, &near, f, labels, bench);
    }
    concourse(b, st, aprons, f);
}
