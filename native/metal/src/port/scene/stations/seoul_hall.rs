//! Seoul's station building above the main-line platforms. Coordinates in
//! metres, +x east and +z south. The line between the rail levels at the two
//! ends supplies the datum, independently of the player's route.
//!
//! Replace the old hall, its stair head enclosures and the two continuous
//! lamp strips together. Keep the platforms, columns, diagonal braces, signs,
//! stair flights and 1.6 m landings in mainline_islands. The building sizes
//! and load paths are visual estimates, not surveyed structural drawings.
use crate::geom::{Matrix4, Vector3, v3};
use crate::material::{Mat, WEB_LOOK};
use crate::model::Range;
use crate::scene::geometry::{Batch, UNITS};
use crate::scene::platform_finish::{OPEN_PAVING, finish_materials};
use std::cell::RefCell;
use std::collections::BTreeMap;

mod ceiling;
mod facade;
mod roof;
mod stairs;

const SOFFIT: f64 = 7.2;
const DECK: f64 = 8.3;
const ROOF: f64 = 20.;
const RUN: f64 = 14.4;
const STAIR_WIDTH: f64 = 3.2;
// The two paths and the space between them follow the second-floor plan.
// Their positions and lengths fit the stair anchors in the railway model.
const BRIDGE: [f64; 2] = [1425., 1443.];
const LINKS: [[f64; 2]; 2] = [[-684., -678.], [-628., -622.]];
// The western sidings and eastern approach rise above the middle track.
// Raise the common datum once, before building posts, signs or stairs.
const LIFT: f64 = 2.45;
const HALF: f64 = STAIR_WIDTH * 0.5 + 0.2;
const DOUBLE: f64 = HALF + 1.80;
const NEAR: f64 = 140.;
type Point = [f64; 3];
type Rows = &'static [[f64; 3]];
type Details = RefCell<BTreeMap<(i32, i32), Batch>>;

/// Take all rows from mainline_islands. The six low islands are in increasing
/// road-number order, 3/4 through 13/14. The high express island is outside.
pub struct Plan {
    pub sides: [[f64; 4]; 3],
    pub islands: [Rows; 6],
    pub stairs: [[f64; 2]; 2],
    pub well: fn([f64; 2]) -> [f64; 2],
    /// The enlarged opening, side panels and relocated lighting form a unit.
    /// False keeps the single 3.6 m opening at roads 7 and 8 as well.
    pub escalator: bool,
}

fn edges(rows: Rows, z: f64) -> [f64; 2] {
    let j = rows.partition_point(|r| r[0] < z).clamp(1, rows.len() - 1);
    let ([a, l, r], [b, u, v]) = (rows[j - 1], rows[j]);
    let t = ((z - a) / (b - a)).clamp(0., 1.);
    [l + (u - l) * t, r + (v - r) * t]
}

fn middle(rows: Rows, z: f64) -> f64 {
    let [l, r] = edges(rows, z);
    (l + r) * 0.5
}

fn cell(x: f64, z: f64) -> (i32, i32) {
    ((x / 250.).floor() as i32, (z / 250.).floor() as i32)
}

#[derive(Clone, Copy)]
struct Site<'a> {
    b: &'a Batch,
    tile: Option<(i32, i32)>,
    base: &'a dyn Fn(f64) -> f64,
    grade: f64,
    shear: f64,
    floor: f64,
    sides: [[f64; 4]; 3],
    islands: [Rows; 6],
    wells: &'a [[f64; 3]],
    escalator: bool,
    details: &'a Details,
}

impl Site<'_> {
    fn owns(&self, x: f64, z: f64) -> bool {
        self.tile.is_none_or(|key| key == cell(x, z))
    }
    fn at(&self, [x, y, z]: Point) -> Vector3 {
        v3(x, (self.base)(z) + y, z)
    }
    // The base interpolates linearly. Applying the same shear to each basis
    // vector keeps neighbouring blocks flush even across a tile boundary.
    fn solid(&self, mat: Mat, p: Point, axes: [Vector3; 3], color: u32) {
        let c = self.at(p);
        let [u, v, w] = axes.map(|mut a| {
            a.y += self.shear * a.z;
            a
        });
        let m = *Matrix4::new().make_basis(u, v, w).set_position(c.x, c.y, c.z);
        self.b.add(&UNITS.unit_box, mat, &m, color);
    }
    fn block(&self, mat: Mat, p: Point, [w, h, d]: Point, color: u32) {
        if self.owns(p[0], p[2]) {
            self.solid(mat, p, [v3(w, 0., 0.), v3(0., h, 0.), v3(0., 0., d)], color);
        }
    }
    fn quad(&self, mat: Mat, points: [Point; 4], color: u32) {
        let mean = |i: usize| points.iter().map(|p| p[i]).sum::<f64>() * 0.25;
        if self.owns(mean(0), mean(2)) {
            let [a, b, c, d] = points.map(|q| self.at(q));
            // A block of the tactile paving is 0.3 m wide.
            let tile = if mat == Mat::BUMPS && !WEB_LOOK { 0.3 } else { 2.4 };
            self.b.quad(mat, a, b, c, d, color, tile);
        }
    }
    fn bar(&self, mat: Mat, a: Point, b: Point, w: f64, h: f64, color: u32) {
        let p: Point = std::array::from_fn(|i| (a[i] + b[i]) * 0.5);
        if !self.owns(p[0], p[2]) {
            return;
        }
        let d = v3(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        if d.length() < 1e-6 {
            return;
        }
        let r = d.x.hypot(d.z);
        let side = if r < 1e-9 { v3(1., 0., 0.) } else { v3(d.z / r, 0., -d.x / r) };
        let up = *Vector3::default().cross_vectors(d, side).normalize();
        self.solid(mat, p, [*side.clone().multiply_scalar(w), *up.clone().multiply_scalar(h), d], color);
    }
    // Group the fine work, rather than creating a new LOD for every mullion.
    fn detail(&self, [x, _, z]: Point, draw: impl FnOnce(&Site<'_>)) {
        if !self.owns(x, z) {
            return;
        }
        let key = ((x / 48.).floor() as i32, (z / 48.).floor() as i32);
        let mut groups = self.details.borrow_mut();
        let b = groups
            .entry(key)
            .or_insert_with(|| Batch::new(&self.b.course, &self.b.kit, "Seoul station details"));
        draw(&Site { b, tile: None, ..*self });
    }
    fn posts_on(&self, index: usize) -> Vec<[f64; 2]> {
        let rows = self.islands[index];
        let first = rows[0][0] + 2.;
        let end = rows.last().unwrap()[0] - 2.;
        let [start, stop, _, _] = self.sides[2];
        // Same pole grid as mainline_islands::island. Leave the flight and
        // the 2.5 m approach at either end clear.
        (0_i32..)
            .map(|i| first + f64::from(i) * 12.)
            .take_while(|&z| z <= end && z <= stop - 0.8)
            .filter(|&z| z >= start && (z <= 1429.1 || z >= 1448.5))
            .map(|z| [middle(rows, z), z])
            .collect()
    }
}

fn finish(b: &Batch, details: Details, base: &dyn Fn(f64) -> f64) {
    for ((i, j), part) in details.into_inner() {
        let (x, z) = ((f64::from(i) + 0.5) * 48., (f64::from(j) + 0.5) * 48.);
        let range = Range {
            center: v3(x, base(z) + 12., z),
            near: 0.,
            far: NEAR,
            hysteresis: 0.,
        };
        for draw in part.finish().draws {
            b.push_within(draw, range);
        }
    }
}

/// Apply to the two rail samples, in place of passing the raw pair to mix.
/// Both the columns below the building and the stair handrails must use it.
pub fn levels(rail: [f64; 2]) -> [f64; 2] {
    rail.map(|y| y + LIFT)
}

/// Never remove a tread from the old flight. For the higher concourse,
/// distribute the rise and the same horizontal run over more treads.
pub fn step_count(rise: f64) -> usize {
    ((rise / 0.18).ceil() as usize).max(48)
}

/// The last 1.6 m are level. Use this longitudinal coordinate when looking
/// up the height of the landing, instead of the foot of the stairs.
pub fn landing([foot, way]: [f64; 2]) -> f64 {
    foot + way * (RUN + 1.6)
}

#[derive(Clone, Copy, Debug)]
struct Flight {
    x: f64,
    stair: [f64; 2],
    hole: [f64; 2],
    floor: f64,
    wide: bool,
}

impl Flight {
    fn half(self) -> f64 {
        if self.wide { DOUBLE } else { HALF }
    }
    fn opening(self) -> Point {
        [self.x, self.hole[0], self.hole[1]]
    }
}

impl Plan {
    fn flights(&self, base: &dyn Fn(f64) -> f64, floor: &dyn Fn(usize, f64) -> f64) -> Vec<Flight> {
        let mut out = Vec::with_capacity(11);
        for (i, rows) in self.islands.into_iter().enumerate() {
            for stair @ [foot, way] in self.stairs {
                // Same cut as has_stair on the six low islands. Roads 3/4
                // do not extend as far north as the first group of stairs.
                let inside = |z: f64| {
                    let [lo, hi] = edges(rows, z);
                    z > rows[0][0] && z < rows.last().unwrap()[0] && hi - lo > STAIR_WIDTH + 2.6
                };
                if !(inside(foot - 3. * way) && inside(foot + (RUN + 3.) * way)) {
                    continue;
                }
                let x = middle(rows, foot + way * RUN * 0.5);
                let low = floor(i, foot);
                let high = base(landing(stair)) + DECK;
                let mut hole = (self.well)(stair);
                let n = step_count(high - low);
                // At a falling rail level a nominal opening can leave too
                // little room over a tread. Extend at the low end only.
                for k in 0..n {
                    let position = |j: usize| foot + way * RUN * j as f64 / n as f64;
                    let y = low + (high - low) * (k + 1) as f64 / n as f64;
                    if base(position(k)).min(base(position(k + 1))) + SOFFIT - y < 2.40 {
                        let from = position(k) - way * 0.04;
                        hole[0] = hole[0].min(from);
                        hole[1] = hole[1].max(from);
                        break;
                    }
                }
                out.push(Flight {
                    x,
                    stair,
                    hole,
                    floor: low,
                    wide: i == 2 && way < 0. && self.escalator,
                });
            }
        }
        out
    }

    /// Draw once per map tile instead of hall(). Supply the same corrected
    /// base as the island builder and its actual platform floor by low-island
    /// index. This call includes the stair heads, not the treads or landing.
    pub fn draw(&self, b: &Batch, tile: (i32, i32), base: &dyn Fn(f64) -> f64, floor: &dyn Fn(usize, f64) -> f64) {
        if tile.0 != -3 || !(4..=6).contains(&tile.1) {
            return;
        }
        if !b.kit.has(OPEN_PAVING) {
            finish_materials(&b.kit);
        }
        let flights = self.flights(base, floor);
        let holes: Vec<_> = flights.iter().copied().map(Flight::opening).collect();
        let details = Details::default();
        let (n, z) = (self.sides[0][0], self.sides[2][1]);
        let grade = (base(z) - base(n)) / (z - n);
        let s = Site {
            b,
            tile: Some(tile),
            base,
            grade,
            shear: grade,
            floor: 0.,
            sides: self.sides,
            islands: self.islands,
            wells: &holes,
            escalator: self.escalator,
            details: &details,
        };
        concourse(&s, &flights);
        facade::draw(&s);
        roof::draw(&s);
        ceiling::draw(&s);
        for f in flights {
            if !s.owns(f.x, f.stair[0]) {
                continue;
            }
            let top = base(landing(f.stair));
            let level = |_: f64| top;
            let head = Site {
                tile: None,
                base: &level,
                shear: 0.,
                floor: f.floor - top,
                escalator: f.wide,
                ..s
            };
            stairs::draw(&head, f.x, f.stair, f.hole);
        }
        finish(b, details, base);
    }
}

#[cfg(test)]
const SIDES: [[f64; 4]; 3] = [
    [1091., 1250., -707., -589.],
    [1250., 1345., -706., -553.],
    [1345., 1515., -706., -578.],
];

// Southern concourse. The shallow bow follows the outline on the station
// directory. Neither the curvature nor the width is a surveyed dimension.
const CROSS: [f64; 2] = [-695., -582.];
const BOW: f64 = 2.;

fn brow(x: f64) -> f64 {
    let u = 2. * (x - CROSS[0]) / (CROSS[1] - CROSS[0]) - 1.;
    BRIDGE[1] - (BOW - 0.10) * u * u
}

// Split only at opening boundaries. In particular, never weld two nearby
// holes into one: a narrow strip of floor between islands can be visible.
fn panels([a, b, l, r]: [f64; 4], holes: &[Flight], mut put: impl FnMut(f64, f64, f64, f64)) {
    let mut cuts = vec![a, b];
    for f in holes {
        for z in f.hole {
            if z > a && z < b {
                cuts.push(z)
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|p, q| (*p - *q).abs() < 1e-6);
    for cut in cuts.windows(2) {
        let (p, q) = (cut[0], cut[1]);
        let m = (p + q) * 0.5;
        let mut open: Vec<_> = holes.iter().filter(|f| f.hole[0] < m && m < f.hole[1]).collect();
        open.sort_by(|a, b| a.x.total_cmp(&b.x));
        let mut x = l;
        for f in open {
            let low = (f.x - f.half()).clamp(l, r);
            if low > x {
                put(x, low, p, q);
            }
            x = x.max((f.x + f.half()).clamp(l, r));
        }
        if x < r {
            put(x, r, p, q);
        }
    }
}

// One upper surface and one continuous soffit. Anchor tile repeats to the
// map even where a well cuts a strip into several separate panels.
fn plate(s: &Site<'_>, corners: [[f64; 2]; 4]) {
    let [x, z] = [0, 1].map(|i| corners.iter().map(|p| p[i]).sum::<f64>() * 0.25);
    if !s.owns(x, z) {
        return;
    }
    for (mat, y, color, tile, order) in [
        (OPEN_PAVING, DECK, 0xd9d9d6, 2.1, [0, 1, 2, 3]),
        (Mat::CEMENT, SOFFIT, 0x77797a, 2.4, [0, 3, 2, 1]),
    ] {
        s.b.quad_uv(
            mat,
            order.map(|i| {
                let [x, z] = corners[i];
                (s.at([x, y, z]), [(x + 700.) / tile, (z - 1100.) / tile])
            }),
            color,
        );
    }
}

fn rectangle(s: &Site<'_>, section: [f64; 4], holes: &[Flight]) {
    panels(section, holes, |w, e, n, z| {
        let cols = ((e - w) / 20.).ceil() as i32;
        let rows = ((z - n) / 20.).ceil() as i32;
        let at = |l: f64, r: f64, i: i32, count: i32| l + (r - l) * f64::from(i) / f64::from(count);
        for i in 0..cols {
            let [l, r] = [i, i + 1].map(|k| at(w, e, k, cols));
            for j in 0..rows {
                let [a, b] = [j, j + 1].map(|k| at(n, z, k, rows));
                plate(s, [[l, a], [l, b], [r, b], [r, a]]);
            }
        }
    });
}

// Clockwise from above, outer face on the right. The posts are inset so
// that their bases and the bottom shoe bear on the edge of the deck.
fn rail(s: &Site<'_>, [x, z]: [f64; 2], [u, v]: [f64; 2]) {
    let length = (u - x).hypot(v - z);
    let count = (length / 2.1).ceil() as i32;
    let at = |t: f64, offset: f64, y: f64| {
        [
            x + (u - x) * t + (v - z) * offset / length,
            y,
            z + (v - z) * t - (u - x) * offset / length,
        ]
    };
    let end = |y, h, w, offset, mat, color| s.bar(mat, at(0., offset, y), at(1., offset, y), w, h, color);
    end((SOFFIT + DECK) * 0.5, DECK - SOFFIT, 0.10, 0.027, Mat::PAINT, 0xc1c6c6);
    end(SOFFIT + 0.14, 0.12, 0.045, -0.038, Mat::STEEL, 0x586066);
    end(DECK + 0.065, 0.14, 0.17, 0.14, Mat::GRANITE, 0x888e90);
    end(DECK + 1.18, 0.076, 0.096, 0.14, Mat::STEEL, 0xc3cbce);
    // A clear upper edge above a blue-grey glass balustrade.
    end(DECK + 0.58, 0.94, 0.035, 0.14, Mat::GLASS, 0x66909a);
    s.detail(at(0.5, 0., DECK), |s| {
        for i in 0..count {
            let t = f64::from(i) / f64::from(count);
            s.block(Mat::STEEL, at(t, 0.14, DECK + 0.63), [0.067, 1.07, 0.067], 0x899398);
        }
        s.bar(
            Mat::STEEL,
            at(0., 0.14, DECK + 1.05),
            at(1., 0.14, DECK + 1.05),
            0.058,
            0.045,
            0x6c7478,
        );
    });
}

fn link(s: &Site<'_>, [w, e]: [f64; 2]) {
    let n = s.sides[1][1];
    let z = BRIDGE[0];
    rectangle(s, [n, z, w, e], &[]);
    let point = |i: i32| n + (z - n) * f64::from(i) / 10.;
    for i in 0..10 {
        let (a, b) = (point(i), point(i + 1));
        rail(s, [w, a], [w, b]);
        rail(s, [e, b], [e, a]);
        for x in [w + 0.37, e - 0.37] {
            // Longitudinal open-web side trusses. The diagonals stay out
            // of the four-metre clear path between the two rows.
            let y = DECK + 3.36;
            s.bar(Mat::STEEL, [x, y, a], [x, y, b], 0.28, 0.32, 0xbfc7cb);
            s.bar(Mat::STEEL, [x, DECK, a], [x, DECK, b], 0.24, 0.28, 0x8c989e);
            let (top, base) = if i % 2 == 0 { (a, b) } else { (b, a) };
            s.bar(Mat::PAINT, [x, y, top], [x, DECK, base], 0.18, 0.20, 0xb4bfc4);
            s.bar(Mat::STEEL, [x, DECK, b], [x, y, b], 0.22, 0.22, 0xb5bdc0);
        }
        s.bar(
            Mat::STEEL,
            [w + 0.36, DECK + 3.36, b],
            [e - 0.36, DECK + 3.36, b],
            0.2,
            0.24,
            0xc4ccce,
        );
        s.detail([(w + e) * 0.5, DECK + 3., b], |s| {
            for x in [w + 1.2, e - 1.2] {
                s.block(Mat::LAMP, [x, DECK + 3.21, b], [0.68, 0.065, 0.123], 0xfefae9);
            }
        });
    }
}

fn concourse(s: &Site<'_>, holes: &[Flight]) {
    for section in &s.sides[..2] {
        rectangle(s, *section, holes);
    }
    for corridor in LINKS {
        link(s, corridor);
    }
    let [w, e] = CROSS;
    let [n, z] = BRIDGE;
    rectangle(s, [n, z - BOW, w, e], holes);
    for [a, b] in [[w, LINKS[0][0]], [LINKS[0][1], LINKS[1][0]], [LINKS[1][1], e]] {
        rail(s, [b, n], [a, n]);
    }
    rail(s, [w, n], [w, brow(w)]);
    rail(s, [e, brow(e)], [e, n]);
    let x = |i| w + (e - w) * f64::from(i) / 32.;
    for i in 0..32 {
        let (l, r) = (x(i), x(i + 1));
        // The bow leaves 100 mm at the ends, avoiding zero-area quads.
        plate(s, [[l, z - BOW], [l, brow(l)], [r, brow(r)], [r, z - BOW]]);
        rail(s, [l, brow(l)], [r, brow(r)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    // Retain the ends (which govern the column grid) and the edge
    // samples around the stairs. Production uses the complete islands.
    #[rustfmt::skip]
    const ROWS: [Rows; 6] = [
        &[[1294.9,-594.05,-583.50], [1415.8,-593.33,-581.80], [1440.,-593.12,-581.75], [1464.2,-592.97,-581.60], [1536.8,-592.40,-581.24]],
        &[[1049.9,-622.60,-609.10], [1224.5,-620.84,-607.54], [1249.4,-620.51,-607.40], [1424.1,-618.81,-605.92], [1449.,-618.70,-605.65], [1623.6,-615.45,-605.07]],
        &[[1078.9,-642.07,-634.42], [1227.6,-644.83,-632.66], [1252.4,-644.69,-632.48], [1425.8,-643.02,-630.90], [1450.6,-642.70,-630.66], [1624.1,-640.96,-628.33]],
        &[[1080.,-660.88,-654.10], [1229.,-661.22,-652.43], [1253.8,-661.18,-652.16], [1427.6,-660.09,-650.10], [1452.4,-659.85,-649.81], [1626.2,-658.72,-648.48]],
        &[[1103.3,-675.55,-671.10], [1227.3,-678.33,-669.77], [1252.2,-678.09,-669.54], [1425.8,-676.81,-667.81], [1450.6,-676.67,-667.63], [1624.3,-675.95,-665.82]],
        &[[1102.5,-699.10,-688.20], [1226.9,-696.41,-687.27], [1251.8,-695.89,-687.12], [1426.,-693.40,-684.74], [1450.9,-693.30,-684.28], [1625.1,-691.65,-681.89]],
    ];

    fn plan(escalator: bool) -> Plan {
        let well = |stair @ [foot, way]: [f64; 2]| {
            let start = foot + way * RUN * (SOFFIT - 2.3 - 0.55) / (DECK - 0.55);
            [start.min(landing(stair)), start.max(landing(stair))]
        };
        Plan {
            sides: SIDES,
            islands: ROWS,
            stairs: [[1240., 1.], [1446., -1.]],
            well,
            escalator,
        }
    }

    fn base(z: f64) -> f64 {
        let [a, b] = levels([35.560, 29.108]);
        a + (b - a) * (z - 1091.) / 424.
    }

    fn floor(i: usize, z: f64) -> f64 {
        if z == 1240. {
            [f64::NAN, 33.514, 32.622, 32.552, 32.649, 32.765][i]
        } else {
            [30.652, 30.811, 31.095, 31.508, 31.946, 32.338][i]
        }
    }

    #[test]
    fn both_landings_follow_rail_grade_without_lifting_the_feet() {
        let plan = plan(true);
        assert_eq!(plan.stairs.map(landing), [1256., 1430.]);
        let mut counts = [Vec::new(), Vec::new()];
        for f in plan.flights(&base, &floor) {
            let rise = base(landing(f.stair)) + DECK - f.floor;
            let n = step_count(rise);
            assert!(rise / n as f64 <= 0.18 && RUN / n as f64 > 0.228);
            assert_eq!(f.hole, (plan.well)(f.stair));
            counts[usize::from(f.stair[1] < 0.)].push(n);
        }
        assert_eq!(counts, [vec![58, 63, 63, 62, 62], vec![59, 58, 56, 54, 52, 49]]);
        // A higher platform under the same deck must extend its own cut
        // uphill of the first step without moving the top landing.
        let high = |_: usize, _: f64| base(1430.) + DECK - 6.4;
        let short = plan.flights(&base, &high).pop().unwrap();
        assert_eq!(step_count(6.4), 48);
        assert_eq!(short.hole[0], 1430.);
        assert!(short.hole[1] > 1438. && short.hole[1] < BRIDGE[1] - BOW);
    }

    #[test]
    fn openings_cross_the_tile_seam_and_only_the_south_pair_widens() {
        let [w, e] = CROSS;
        let south = [BRIDGE[0], BRIDGE[1] - BOW, w, e];
        for paired in [false, true] {
            let holes = plan(paired).flights(&base, &floor);
            assert_eq!(holes.len(), 11);
            assert_eq!(holes.iter().filter(|f| f.wide).count(), usize::from(paired));
            assert_eq!(holes.iter().filter(|f| f.hole[0] < 1250. && f.hole[1] > 1250.).count(), 5);
            let mut removed = 0.;
            for bounds @ [a, b, l, r] in [SIDES[0], SIDES[1], south] {
                removed += (b - a) * (r - l);
                panels(bounds, &holes, |x, u, z, v| {
                    assert!(l <= x && x < u && u <= r && a <= z && z < v && v <= b);
                    removed -= (u - x) * (v - z);
                    for f in &holes {
                        assert!(f.x + f.half() <= x || f.x - f.half() >= u || f.hole[1] <= z || f.hole[0] >= v);
                    }
                });
            }
            let expected: f64 = holes.iter().map(|f| 2. * f.half() * (f.hole[1] - f.hole[0])).sum();
            assert!((removed - expected).abs() < 1e-7);
            if let Some(f) = holes.iter().find(|f| f.wide) {
                assert!((f.x + 636.813226).abs() < 1e-6);
                for z in [1430., 1446.4] {
                    let [l, r] = edges(ROWS[2], z);
                    assert!((f.x - l).min(r - f.x) > f.half() + 2.34);
                }
            }
        }
    }

    #[test]
    fn mapped_hall_emits_finite_geometry_on_three_tiles() {
        let source = batch();
        for tile in [(-4, 5), (-3, 4), (-3, 5), (-3, 6), (-3, 7)] {
            let b = Batch::new(&source.course, &source.kit, "Seoul station");
            plan(true).draw(&b, tile, &base, &floor);
            let model = b.finish();
            assert_eq!(!model.draws.is_empty(), tile.0 == -3 && (4..=6).contains(&tile.1));
            for d in model.draws {
                let Shape::Standard(g) = &d.shape else { panic!("unexpected mesh") };
                assert!(g.indices.iter().all(|&i| (i as usize) < g.vertices.len()));
                for vertex in &g.vertices {
                    assert!(vertex.position.iter().chain(&vertex.normal).all(|x| x.is_finite()));
                }
                for item in &d.instances {
                    assert!(item.matrix().elements.iter().all(|x| x.is_finite()));
                }
                if let Some(r) = d.range {
                    assert!(r.center.to_array().iter().all(|x| x.is_finite()));
                    assert!(r.far == NEAR || r.near == NEAR);
                }
            }
        }
    }
}
