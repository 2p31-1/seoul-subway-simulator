//! src/scene/stations/sindun.ts
//!
//! Sindundoyechon. The platforms lie in a cutting between walls of moulded
//! stone, and the ticket hall crosses the tracks one floor above the street.
//! Sources are in docs/seoul-gyeonggang-platforms.md. Levels are estimated
//! from the ground around the station, stairs and catenary, in metres.
use super::escalator_gates::prints;
use super::moving_stairs::{Climb, Side};
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::rail_ground::{bank_surface, rail_foot};
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::signs::Signs;
use crate::scene::way::gap_at;
use std::sync::{Arc, LazyLock};

pub fn sindun(c: &Course, st: &Platform) -> bool {
    c.line.code == "Kh" && st.stop.code == "K416"
}

const CREAM: u32 = 0xe6dfc9;
const SILVER: u32 = 0xb9bdbe;
const GREEN: u32 = 0x4f8f82;
const ORANGE: u32 = 0xd98a4c;
const STONE: u32 = 0xe2ddd6;
const FLOOR: f64 = 7.62;

/// Natural ground above the rail, by distance towards Yeoju from the stop.
const GROUND: [[f64; 2]; 9] = [[-280., 9.6], [-200., 6.4], [-120., 5.], [-60., 4.6], [60., 4.3], [200., 4.2], [260., 3.4], [310., 1.8], [345., 0.4]];
pub fn cut_top(u: f64) -> f64 {
    if u <= GROUND[0][0] {
        return GROUND[0][1];
    }
    for w in GROUND.windows(2) {
        let ([p, h], [q, y]) = (w[0], w[1]);
        if u <= q {
            return h + (y - h) * (u - p) / (q - p);
        }
    }
    0.
}
/// Reach of the terrain cut beside the walls, instead of a broad valley.
pub fn walled_cut(c: &Course, d: f64) -> Option<[f64; 2]> {
    if c.line.code != "Kh" {
        return None;
    }
    let st = c.stations.iter().find(|s| s.stop.code == "K416")?;
    let u = (d - st.d) * c.dir;
    (u > -300. && u < 345.).then_some([34., 84.])
}

/// Two legs where the line runs on a bank above the paddies although the
/// straight ground estimate between the stations lies well above it: past
/// this cutting (y1SC3C0GhiI 1761-1815 s) and from the Omokcheon tunnel to
/// Eocheon (9Ea7jFvnkZQ 18-36 s).
pub fn open_fields(c: &Course, d: f64) -> bool {
    let (code, from, to) = match &*c.line.code {
        "Kh" => ("K416", 0., 1650.),
        "Kd" => ("K247", 1250., 3950.),
        _ => return false,
    };
    c.stations.iter().find(|s| s.stop.code == code).is_some_and(|st| {
        let u = (d - st.d) * c.dir;
        u >= from && u < to
    })
}

/// Hall outline from the map, as in gyeonggang.rs: 30 m along the line and
/// 43 m across it, with the street front on the right towards Yeoju.
const FROM: f64 = 4.;
const TO: f64 = 34.;
const NEAR: f64 = -12.5;
const FAR: f64 = 30.5;
pub fn sindun_hall(c: &Course, st: &Platform, d: f64) -> bool {
    let u = (d - st.d) * c.dir;
    sindun(c, st) && u > FROM - 0.3 && u < TO + 0.3
}
/// The granite before the street front: its middle and its length along the
/// line, its middle and its width across it.
const GRANITE: [f64; 4] = [(FROM + TO) / 2., 36., FAR + 8.4, 16.];
/// The level of that granite where it lies under a place, in the world. It is
/// measured from the track to Yeoju, as in `building`.
pub fn sindun_granite(c: &Course, st: &Platform, d: f64, q: f64) -> Option<f64> {
    let [u, long, x, wide] = GRANITE;
    let across = if c.dir > 0. { q } else { gap_at(c, st.d) - q };
    let on = js::abs((d - st.d) * c.dir - u) < long / 2. && js::abs(across - x) < wide / 2.;
    on.then(|| c.frame(st.d + c.dir * u).y + cut_top(u) - 0.02)
}
const CROWN: [[f64; 2]; 10] =
    [[-15.7, 9.6], [-15.7, 11.9], [-14.8, 12.9], [-10., 13.8], [-4., 14.2], [4., 14.2], [10., 13.8], [14.8, 12.9], [15.7, 11.9], [15.7, 9.6]];
static POT: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let outline = [[0., 0.], [1.3, 0.], [2.1, 0.8], [2.5, 1.9], [2.35, 2.9], [1.7, 3.6], [1.62, 3.8], [2.02, 4.05], [1.9, 4.1], [1.45, 3.8]];
    Arc::new(LatheGeometry(&outline.map(|[x, y]| v2(x, y)), &[28.]).bound())
});

/// The canopies stop at the hall, which covers the platforms itself. The one
/// on the side of Pangyo also gives way to the stairs just before it. Returns
/// both runs and that opening.
pub fn sindun_roof(c: &Course, st: &Platform, a: f64, z: f64) -> ([[f64; 2]; 2], [f64; 2]) {
    let near = st.d + c.dir * FROM;
    let far = st.d + c.dir * TO;
    let stairs = st.d - c.dir * 1.5;
    let runs = if c.dir > 0. { [[a, near], [far, z]] } else { [[a, far], [near, z]] };
    (runs, [js::min(near, stairs), js::max(near, stairs)])
}

pub fn sindun_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, a: f64, z: f64, f: f64) {
    for &Apron { left, right, fence } in aprons {
        let wall = if fence < 0. { left } else { right };
        let center = (left + right) / 2.;
        retaining(b, a, z, wall, fence, f, st);
        rise(b, st, center + fence * 1.42, fence, f, labels);
    }
    cutting(b, st, a, z);
    building(b, st, aprons, labels, f);
    super::gyeongchun_rooms::sindun_plan(b, st, aprons, [NEAR, FAR], FLOOR);
}

/// Height of the grass that `retaining` and `cutting` lay over the terrain
/// beside the cut. The terrain itself is dug out too broadly there.
pub fn lawn(c: &Course, ground: impl Fn(f64, f64) -> f64, x: f64, z: f64) -> Option<f64> {
    if c.line.code != "Kh" {
        return None;
    }
    let st = c.stations.iter().find(|s| s.stop.code == "K416")?;
    let mut d = st.d;
    for _ in 0..6 {
        let p = c.frame(d);
        d += (x - p.x) * p.dx + (z - p.z) * p.dz;
    }
    let u = (d - st.d) * c.dir;
    if !(u > -272. && u < 338.) {
        return None;
    }
    let p = c.frame(d);
    let q = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d);
    let gap = gap_at(c, d);
    let (s, off) = if q > gap / 2. { (1., q - gap) } else { (-1., -q) };
    let top = cut_top(u);
    // From the edge: where the level strip begins, where it ends, and the toe.
    let [near, level, toe] = if js::abs(d - st.d) < st.half + 0.5 {
        [7.7, 12.3, 44.3]
    } else {
        let k = js::max(0.05, top / 4.4);
        [4.3 + 6.4 * k, 4.3 + 10. * k, 4.3 + 31. * k]
    };
    if off < near || off > toe {
        return None;
    }
    let r = (if s > 0. { gap + toe } else { -toe }) * c.layout_sign(d);
    let low = js::min(top, ground(p.x - p.dz * p.onto(r), p.z + p.dx * p.onto(r)) - p.y + 0.05);
    let t = js::max(0., (off - level) / (toe - level));
    Some(p.y + top + 0.05 + (low - top) * t)
}

/// The wall is cast in large irregular blocks. Ribs mark the joints.
fn retaining(b: &Batch, a: f64, z: f64, x: f64, s: f64, f: f64, st: &Platform) {
    let c = &*b.course;
    let top = |d: f64| cut_top((d - st.d) * c.dir) + 0.55;
    let land = |d: f64, q: f64| js::min(top(d) - 0.55, rail_foot(c, d, q, top(d) - 1.4, 0., 0.) + 0.85);
    // The moulded stones are read at 5 m, near the middle of the wall's range.
    let face = [P(x + s * 0.06, -1.), P(x + s * 0.06, 5.), P(x + s * 0.46, 5.4), P(x + s * 0.46, 4.8)];
    let height = |d: f64, _: f64, y: f64| {
        if y < 0. {
            y
        } else if y == 4.8 {
            top(d) - 0.6
        } else {
            top(d)
        }
    };
    b.sweep_with(mat("wall-rubble"), a - 0.5, z + 0.5, &face, STONE, 2., 4., Sweep { height: Some(&height), ..Default::default() });
    for d in js::upto(a + 3.6, z, 3.6) {
        b.box_(Mat::CEMENT, d, x + s * 0.05, (top(d) + f) / 2., 0.05, top(d) - f, 0.03, 0x9b958d);
    }
    b.sweep(Mat::STEEL, a, z, &[P(x - s * 0.02, f + 0.62), P(x - s * 0.1, f + 0.62), P(x - s * 0.1, f + 0.68)], 0x9aa0a0, 1., 3.2);
    let mut turf = [P(x + s * 0.4, 1.), P(x + s * 5., 1.), P(x + s * 37., 0.)];
    if s <= 0. {
        turf.reverse();
    }
    let slope = |d: f64, q: f64, y: f64| if y == 1. { top(d) - 0.5 } else { land(d, q) };
    b.sweep_with(bank_surface(b), a - 0.5, z + 0.5, &turf, 0xffffff, 23., 5., Sweep { height: Some(&slope), ..Default::default() });
    // Mesh fence on the coping.
    let rail = |d: f64, _: f64, y: f64| top(d) + y;
    for h in [0.62, 1.12, 1.62] {
        let o = Sweep { height: Some(&rail), ..Default::default() };
        b.sweep_with(Mat::STEEL, a, z, &[P(x + s * 0.24, h), P(x + s * 0.28, h + 0.03)], 0x5f7f6c, 2., 8., o);
    }
    for d in js::upto(a + 1., z, 2.4) {
        b.box_(Mat::STEEL, d, x + s * 0.26, top(d) + 0.86, 0.05, 1.72, 0.05, 0x5f7f6c);
    }
}

/// Beyond the platforms a low wall holds the foot of the planted slope.
fn cutting(b: &Batch, st: &Platform, a: f64, z: f64) {
    let c = &*b.course;
    let dir = c.dir;
    let mouth = st.d - dir * 272.;
    let end = st.d + dir * 338.;
    let runs = if dir > 0. { [[mouth, a - 0.5], [z + 0.5, end]] } else { [[end, a - 0.5], [z + 0.5, mouth]] };
    let top = |d: f64| cut_top((d - st.d) * dir);
    let stretch = |d: f64| js::max(0.05, top(d) / 4.4);
    let curb = |d: f64| js::min(1.05, top(d));
    for [u, v] in runs {
        for s in [-1., 1.] {
            let edge = |d: f64| if s < 0. { -4.3 } else { gap_at(c, d) + 4.3 };
            let side = |points: &[ProfilePoint]| -> Vec<ProfilePoint> {
                if s > 0. { points.to_vec() } else { points.iter().rev().map(|&[x, y, k]| [-x, y, k]).collect() }
            };
            let wall = |d: f64, _: f64, y: f64| if y == 1. { curb(d) } else { y };
            let o = Sweep { shift: Some(&edge), height: Some(&wall), ..Default::default() };
            b.sweep_with(Mat::CEMENT, u, v, &side(&[P(0., -1.2), P(0., 1.), P(0.3, 1.), P(0.3, 0.4)]), 0xa9a79d, 2.4, 5., o);
            let bank = |d: f64, x: f64, y: f64| {
                if y == 1. {
                    curb(d) - 0.06
                } else if y == 2. {
                    curb(d) + (top(d) - curb(d)) * 0.52
                } else if y == 3. || y == 4. {
                    top(d)
                } else {
                    js::min(top(d), rail_foot(c, d, edge(d) + x * stretch(d), top(d) - 1.1, 0., 0.) + 0.85)
                }
            };
            let o = Sweep { shift: Some(&edge), stretch: Some(&stretch), height: Some(&bank), ..Default::default() };
            b.sweep_with(bank_surface(b), u, v, &side(&[P(0.3, 1.), P(3.2, 2.), P(6.4, 3.), P(10., 4.), P(31., 5.)]), 0xffffff, 23., 5., o);
            if !b.kit.has(FOLIAGE) {
                continue;
            }
            // Thickets cover both slopes. Past the road bridge the left one carries
            // full trees (y1SC3C0GhiI 1746-1764 s, 1668-1680 s).
            let from = js::ceil((u - st.d) * dir / 1.7);
            let to = js::floor((v - st.d) * dir / 1.7);
            for i in js::range_to(js::min(from, to), js::max(from, to)) {
                let salt = if s * dir > 0. { 0x31a7 } else { 0x6c05 };
                let rng = random((js::imul(js::to_int32(i + 400.), js::to_int32(2654435761.)) ^ salt) as f64);
                let d = st.d + dir * (i + rng.next() * 0.8) * 1.7;
                if d < u + 1. || d > v - 1. || top(d) < 0.8 || js::abs(i * 1.7 - 147.) < 9. || js::abs(i * 1.7 + 157.) < 12. {
                    continue;
                }
                let tall = s * dir < 0. && i > 90.;
                for [t, h] in [[1.4, 0.9], [3.6, 1.2], [6., if tall { 2.6 } else { 1.5 }], [9., if tall { 4.2 } else { 2.1 }]] {
                    let x = t + rng.next() * 1.8;
                    let height = h * (0.8 + rng.next() * 0.7);
                    let salt = rng.next() * 4294967296.;
                    if rng.next() < 0.2 {
                        continue;
                    }
                    let f = js::min(1., (x - 0.3) / 6.1);
                    let p = b.coord(d, edge(d) + s * x * stretch(d), curb(d) + (top(d) - curb(d)) * f);
                    tree(b, p.x, p.y, p.z, height, &random(salt), 1.4 + height * 0.5 + rng.next() * 0.6, true);
                }
            }
        }
    }
}

/// Escalator and steps climb towards the hall under a glazed lean-to.
fn rise(b: &Batch, st: &Platform, x: f64, s: f64, f: f64, labels: &Signs) {
    let dir = b.course.dir;
    let d = |u: f64| st.d + dir * u;
    let start = -3.6;
    let run = 13.4;
    let n = 40.;
    let up = |u: f64| f + (FLOOR - f) * js::max(0., js::min(1., (u - start) / run));
    for i in js::range(0., n) {
        let u = start + (i + 0.5) * run / n;
        let h = up(start + (i + 1.) * run / n);
        b.box_(Mat::CEMENT, d(u), x - s * 0.62, (f + h) / 2., 1.1, h - f, run / n + 0.006, 0xa8a59d);
    }
    // The escalator ends level before the hall. Deep green panes, dark posts
    // before the first step (#19707).
    let climb = {
        let steps = js::ceil((FLOOR - f) / 0.2);
        Climb { b, d: d(start), way: dir, f, steps, run: (run - 1.) / steps, rise: (FLOOR - f) / steps, drift: 0., crest: true }
    };
    climb.lane(x + s * 0.57, 0.9);
    climb.rig(|r| prints(r, &[x + s * 0.57], 1.25));
    for q in [0.05, 1.09] {
        climb.side(x + s * q, Side::Tint(0x2f7a62));
        b.box_(Mat::PAINT, d(start - 1.4), x + s * q, f + 0.53, 0.13, 1.06, 0.16, 0x1f2123);
        for i in js::range(0., 4.) {
            b.box_(Mat::PAINT, d(start - 1.483), x + s * q, f + 0.31 + i * 0.14, 0.066, 0.066, 0.01, 0xe6e6e2);
        }
    }
    b.box_(Mat::STEEL, d(start + run - 0.5), x + s * 0.57, FLOOR - 0.06, 1.1, 0.12, 1., 0x9a9c9b);
    for q in [-1.14, -0.1] {
        b.rod(Mat::STEEL, b.coord(d(start), x + s * q, f + 0.92), b.coord(d(start + run), x + s * q, FLOOR + 0.92), 0.025, 0xc2c6c5, 0.);
        b.rod(Mat::STEEL, b.coord(d(start), x + s * q, f + 0.5), b.coord(d(start + run), x + s * q, FLOOR + 0.5), 0.025, 0xc2c6c5, 0.);
    }
    for q in [-1.22, 1.2] {
        let p = b.coord(d(start), x + s * q, f + 0.05);
        let r = b.coord(d(start + run), x + s * q, FLOOR + 0.05);
        let t = b.coord(d(start + run), x + s * q, FLOOR + 2.6);
        let v = b.coord(d(start), x + s * q, f + 2.6);
        b.quad(Mat::GLASS, p, r, t, v, 0x7fb0a5, 1.);
        b.quad(Mat::GLASS, v, t, r, p, 0x7fb0a5, 1.);
        for i in js::range_to(0., 6.) {
            let u = start + run * i / 6.;
            b.box_(Mat::PAINT, d(u), x + s * q, up(u) + 1.35, 0.09, 2.7, 0.09, SILVER);
        }
        b.rod(Mat::PAINT, v, t, 0.07, SILVER, 0.);
    }
    // Metal roof over the steps, seen from the hall windows.
    let lid = |u: f64, q: f64| b.coord(d(u), x + s * q, up(u) + 2.72);
    b.quad(Mat::BASE, lid(start - 0.8, -1.5), lid(start + run, -1.5), lid(start + run, 1.4), lid(start - 0.8, 1.4), SILVER, 1.);
    b.quad(Mat::BASE, lid(start - 0.8, 1.4), lid(start + run, 1.4), lid(start + run, -1.5), lid(start - 0.8, -1.5), 0xd2d0c6, 1.);
    let sign = d(start - 0.7);
    b.box_(Mat::RUBBER, sign, x, f + 2.62, 2.35, 0.5, 0.16, 0x172336);
    b.face(labels.exit, sign - dir * 0.09, x, f + 2.62, 2.28, 0.46, if dir > 0. { 0. } else { PI }, WHITE, 0.);
    for q in [-0.8, 0.8] {
        b.pole(Mat::STEEL, sign, x + q, f + 3.2, 0.024, 0.7, 0x8b8f90);
    }
    b.box_(Mat::BUMPS, d(start - 0.6), x, f + 0.0105, 2.3, 0.026, 0.4, WHITE);
}

fn building(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64) {
    let dir = b.course.dir;
    let d = |u: f64| st.d + dir * u;
    let um = (FROM + TO) / 2.;
    let gap = gap_at(&b.course, st.d);
    // Offsets are from the track to Yeoju, whichever way the train goes. The
    // door on the map is 24.4 m from it.
    let x = |q: f64| if dir > 0. { q } else { gap - q };
    let rng = random(416.);
    let street = cut_top(um);
    let slab = |u: f64, v: f64, l: f64, r: f64| b.box_(Mat::CEMENT, d((u + v) / 2.), (l + r) / 2., 7.04, r - l, 1.04, v - u, 0x9d9b94);
    let lo = js::min(x(NEAR), x(FAR));
    let hi = js::max(x(NEAR), x(FAR));
    slab(FROM + 7.2, TO, lo, hi);
    // The stairs come up through the slab above the outer half of each side.
    let mut inner: Vec<f64> = aprons.iter().map(|p| (p.left + p.right) / 2.).collect();
    js::sort_by(&mut inner, |p, q| p - q);
    slab(FROM, FROM + 7.2, inner[0] + 0.1, inner[1] - 0.1);
    // Cream panels under the slab over both platforms, clear of the stairs.
    for &Apron { left, right, fence: s } in aprons {
        let mid = (left + right) / 2.;
        let (edge, wall) = if s > 0. { (left, right) } else { (right, left) };
        for (u, v, end) in [(FROM, FROM + 7.2, mid), (FROM + 7.2, TO, wall)] {
            b.box_(Mat::PAINT, d((u + v) / 2.), (edge + end) / 2., 6.47, js::abs(end - edge), 0.09, v - u, 0xe9e2cb);
        }
        // Dark bands across the floor, as under the canopies.
        for u in js::upto(FROM + 1.5, TO, 2.95) {
            let (aside, less) = if u < FROM + 10. { (s * 1.05, 4.9) } else { (0., 2.7) };
            b.box_(Mat::GRANITE, d(u), mid - aside, f + 0.0013, right - left - less, 0.016, 0.6, 0x626365);
        }
    }
    for u in js::upto(FROM + 2., TO, 4.) {
        b.box_(Mat::PAINT, d(u), gap / 2., 6.42, inner[1] - inner[0], 0.2, 0.3, 0x8d8f8c);
    }
    for u in [FROM + 8.2, FROM + 19., TO - 1.2] {
        for q in [inner[0] - 2.6, inner[1] + 2.6] {
            b.box_(Mat::BASE, d(u), q, 2.6, 0.62, 7.9, 0.62, 0xd9d8d0);
        }
    }

    // Silver roof curved along the line and turned down over both ends.
    let p = |i: usize, q: f64, off: f64| b.coord(d(um + CROWN[i][0]), x(q), CROWN[i][1] + off);
    for i in 1..CROWN.len() {
        b.quad(Mat::STEEL, p(i - 1, NEAR - 0.7, 0.), p(i, NEAR - 0.7, 0.), p(i, FAR + 0.7, 0.), p(i - 1, FAR + 0.7, 0.), SILVER, 1.);
        b.quad(Mat::STEEL, p(i - 1, FAR + 0.7, 0.), p(i, FAR + 0.7, 0.), p(i, NEAR - 0.7, 0.), p(i - 1, NEAR - 0.7, 0.), SILVER, 1.);
    }
    for i in 1..CROWN.len() {
        for k in js::range_to(0., 14.) {
            let q = NEAR - 0.7 + (FAR - NEAR + 1.4) * k / 14.;
            b.rod(Mat::STEEL, p(i - 1, q, 0.03), p(i, q, 0.03), 0.045, 0xa4a9ab, 0.);
        }
    }

    // Street and rear fronts under the curve.
    for (q, front) in [(FAR, true), (NEAR, false)] {
        let o = if front { 1. } else { -1. };
        let s = o * dir;
        let window = if front { 25. } else { 20. };
        let at = |u: f64, y: f64| b.coord(d(um + u), x(q), y);
        for i in 2..CROWN.len() - 1 {
            let [u, h] = CROWN[i - 1];
            let [v, k] = CROWN[i];
            b.quad(Mat::BASE, at(u, 7.4), at(v, 7.4), at(v, k), at(u, h), CREAM, 1.);
            b.quad(Mat::BASE, at(u, h), at(v, k), at(v, 7.4), at(u, 7.4), CREAM, 1.);
        }
        b.box_(Mat::GLASS, d(um - 1.), x(q + o * 0.06), 9.1, 0.08, 2.5, window, GREEN);
        for j in js::range_to(-8., 8.) {
            b.box_(Mat::STEEL, d(um - 1. + j * 1.5), x(q + o * 0.11), 9.1, 0.07, 2.5, 0.07, 0xd4d8d6);
        }
        b.box_(Mat::STEEL, d(um - 1.), x(q + o * 0.11), 9.1, 0.08, 0.07, window, 0xd4d8d6);
        // Fired tiles are set at random between the plain panels.
        for _ in 0..(if front { 46 } else { 18 }) {
            let u = -14. + rng.next() * 28.;
            let y = 10.7 + rng.next() * (3. - js::abs(u) * 0.12);
            b.box_(Mat::BASE, d(um + u), x(q + o * 0.03), y, 0.05, 0.62, 0.42, if rng.next() < 0.7 { ORANGE } else { 0xc9a27c });
        }
        b.box_(Mat::BASE, d(um), x(q - o * 0.4), (street + 7.2) / 2. - 0.6, 0.8, 8.4 - street, 30., 0xdcd9cf);
        for j in js::range_to(-6., 6.) {
            b.box_(Mat::STEEL, d(um + j * 2.2), x(q + o * 0.05), street + 1.9, 0.08, 1.05, 1.9, 0x9ea3a3);
        }
        b.box_(Mat::PAINT, d(um), x(q + o * 0.06), street + 3., 0.1, 0.16, 30., 0xf0eee6);
        b.box_(Mat::STEEL, d(um - 2.), x(q + o * 0.12), 11.95, 0.1, 0.1, 14., SILVER);
        b.face(labels.exterior, d(um - 2.), x(q + o * 0.2), 12.1, 10.5, 2.1, s * HALF, WHITE, 0.);
    }
    // Ends over the railway with a long window band.
    for u in [FROM, TO] {
        let o = if u == FROM { -1. } else { 1. };
        let span = hi - lo;
        let mid = (lo + hi) / 2.;
        b.box_(Mat::BASE, d(u), mid, 8., span, 1.2, 0.3, CREAM);
        b.box_(Mat::BASE, d(u), mid, 11.2, span, 1.6, 0.3, CREAM);
        b.box_(Mat::GLASS, d(u), mid, 9.5, span, 1.9, 0.12, 0x86aaa6);
        for k in js::range_to(0., 28.) {
            b.box_(Mat::STEEL, d(u + o * 0.08), lo + span * k / 28., 9.5, 0.09, 1.9, 0.12, 0xe2e4e0);
        }
    }
    // The street floor stands clear of the wall beside the platform.
    let wall = js::max_of(aprons.iter().map(|o| if dir > 0. { o.right } else { gap - o.left })) + 0.9;
    let depth = FAR - wall;
    b.box_(Mat::BASE, d(um), x(wall + depth / 2.), (street + 6.5) / 2. - 0.5, depth - 0.9, 7.5 - street, 29.4, CREAM);

    // Glazed lift, entrance at the end of the hall and the potter's jar.
    // Both fronts have one, at the end towards Icheon (19313 and 19781).
    let top = 13.2;
    for lift in [x(FAR + 2.), x(NEAR - 2.)] {
        b.box_(Mat::GLASS, d(um + 12.6), lift, (street + top) / 2., 3.5, top - street, 3.3, 0x9fc8c0);
        for k in [-1., 1.] {
            for o in [-1., 1.] {
                b.box_(Mat::STEEL, d(um + 12.6 + k * 1.65), lift + o * 1.75, (street + top) / 2., 0.16, top - street, 0.16, 0xd5d9d7);
            }
        }
        for y in js::upto(street + 2.4, top, 2.4) {
            b.box_(Mat::STEEL, d(um + 12.6), lift, y, 3.6, 0.12, 3.4, 0xd5d9d7);
        }
        b.box_(Mat::STEEL, d(um + 12.6), lift, top + 0.1, 3.9, 0.2, 3.7, SILVER);
    }
    for o in [-1., 1.] {
        let door = d(um + o * 15.3);
        let q = x(FAR - 6.);
        b.box_(Mat::RUBBER, door, q, street + 1.5, 4.6, 3., 0.5, 0x33393a);
        b.box_(Mat::BASE, door + dir * o * 0.1, q + 2.7 * dir, street + 1.6, 0.8, 3.2, 0.7, 0xe0b43f);
        b.box_(Mat::PAINT, door + dir * o * 0.35, q, street + 3.3, 5.4, 0.62, 0.16, 0x1d53a4);
        super::kh_survey::end_door(b, labels.entrance, door + dir * o * 0.35, q, street + 3.3, o);
        b.box_(Mat::STEEL, door + dir * o * 2.2, q, street + 3.9, 7., 0.16, 4., 0x596066);
        for k in [-1., 1.] {
            b.pole(Mat::STEEL, door + dir * o * 3.8, q + k * 3., street + 1.95, 0.13, 3.9, 0x596066);
        }
    }
    // The jar stands before the lift, with an arm reaching up to its rim from
    // the left (19313, 19710 and 40525).
    let jar = x(FAR + 9.5);
    let at = um + 8.;
    b.pole(Mat::GRANITE, d(at), jar, street + 0.1, 3.9, 0.5, 0xb7b4ac);
    b.pole(Mat::BASE, d(at), jar, street + 0.16, 3.5, 0.5, 0x607548);
    b.place(&POT, Mat::BASE, d(at), jar, street + 0.36, 1., 1., 1., 0x8c6a3a);
    let arm = |u: f64, h: f64| b.coord(d(at + u), jar, street + h);
    b.rod(Mat::BASE, arm(-4.6, 0.9), arm(-1.9, 2.9), 0.5, 0xa07a40, 0.);
    b.rod(Mat::BASE, arm(-1.9, 2.9), arm(-0.5, 3.7), 0.36, 0xa07a40, 0.);
    let [at, long, q, wide] = GRANITE;
    b.box_(Mat::GRANITE, d(at), x(q), street - 0.82, wide, 1.6, long, 0xc4bdb1);
}
