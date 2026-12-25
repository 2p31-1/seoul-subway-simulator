//! Landmarks a short walk from the stations of Lines 7 and 8: the World Peace
//! Gate with its rows of columns at Mongchontoseong (7641, 47370, 47371), the
//! main gate of Children's Grand Park (3613) and the gate of the university
//! across the road (3615). Places follow the map (nodes 6833708759,
//! 6833708760 and 13797831101, ways 1218503081 to 1218503089, 1218503866 to
//! 1218503879 and 416764452). Sizes are read from the photographs against the
//! people and the spacing of the piers. The paintings are reduced to patches of
//! their colours and the boards carry no letters.
use super::lot::{Point, RED_BLOCK, paved, within};
use super::line34_town::{Site, axes};
use super::town_parts::{Block, Pen, Spot, sides, turn};
use crate::geom::{Vector3, triangulate_shape, v2, v3};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::land::Land;
use crate::scene::materials::LightMode;
use crate::scene::seoul_landmarks::pavement;
use crate::scene::street_finish::street_materials;
use crate::scene::subway_entrances::at_entrance;

const SIDES: [f64; 2] = [-1., 1.];
/// Children's Grand Park: rows of teal tiles, painted rafters, edge, hips.
const TEAL: [u32; 5] = [0x35666b, 0x274d52, 0x2c5a4c, 0x5f7470, 0xa9a596];
const SLATE: [u32; 5] = [0x474c50, 0x34383b, 0x35604c, 0x5d6162, 0x6a6d6e];
const RED: u32 = 0x7d3029;
const MAROON: u32 = 0x4d2826;

/// Middle and turn of the Peace Gate, u to the south and v to the west.
const PEACE: (f64, f64, f64) = (12141.7, 5295.8, -1.2218);
/// First column of each row, and the way from one to the next.
const ROWS: [Spot; 2] = [[12015.5, 5311.5], [12033.8, 5362.]];
const PITCH: Spot = [9.32, -3.41];
const COLUMNS: usize = 11;
/// Middle of the university gate, u to the north and v to the road.
const CAMPUS: (f64, f64, f64) = (8574.9, 1874.5, 1.122);

/// Middle of the brick space before the park gate.
const PARK: (f64, f64) = (8668., 1838.);

/// Paved ground between the rows, up to the far side of the gate.
const PLAZA: [Point; 4] = [[12001.2, 5312.3], [12151.6, 5257.6], [12174.5, 5320.4], [12024.1, 5375.1]];
/// Brick space before the park gate, inside the footway of the road (way 629007091).
/// and through the gate itself.
const FORECOURT: [Point; 12] = [
    [8663.4, 1788.8],
    [8675.4, 1794.],
    [8684.4, 1812.],
    [8690.6, 1826.],
    [8689.5, 1828.3],
    [8701.8, 1834.3],
    [8691.4, 1855.8],
    [8679.1, 1849.9],
    [8677.9, 1852.6],
    [8672.2, 1885.1],
    [8648.4, 1875.4],
    [8648.4, 1826.],
];

/// Whether a plant of this width would reach the paving above.
pub fn landmark_ground(x: f64, z: f64, width: f64) -> bool {
    let near = |cx: f64, cz: f64, r: f64| js::abs(x - cx) < r && js::abs(z - cz) < r;
    if !near(12088., 5316., 110.) && !near(8668., 1838., 70.) && !near(CAMPUS.0, CAMPUS.1, 30.) {
        return false;
    }
    let r = js::min(width * 0.4, 3.);
    let at = |d: f64, e: f64| {
        let (x, z) = (x + d * r, z + e * r);
        within(&PLAZA, x, z) || within(&FORECOURT, x, z) || {
            let (s, c) = js::sin_cos(CAMPUS.2);
            let (dx, dz) = (x - CAMPUS.0, z - CAMPUS.1);
            js::abs(dx * c - dz * s) < 13. && js::abs(dx * s + dz * c) < 7.
        }
    };
    [(0., 0.), (1., 0.), (-1., 0.), (0., 1.), (0., -1.)].iter().any(|&(d, e)| at(d, e))
}

/// Buildings of the common data that these models replace.
pub fn line78_block(x: f64, z: f64) -> Option<Block> {
    ((x, z) == (8692., 1843.)).then(|| Block { height: 12.6, draw: Some(park_gate), ..Block::default() })
}

/// The tile that holds a place.
pub(super) fn tile_of(x: f64, z: f64) -> (i32, i32) {
    ((x / 176.).floor() as i32, (z / 176.).floor() as i32)
}
/// Whether a tile holds one of the landmarks. The Peace Gate stands in a park
/// where the records have no building, so nothing else asks for its tile.
pub fn has_landmark(tile: (i32, i32)) -> bool {
    [(PEACE.0, PEACE.1), (CAMPUS.0, CAMPUS.1), PARK].iter().any(|&(x, z)| tile == tile_of(x, z))
}

/// Landmarks the building records leave out, with the tile that holds each.
pub fn line78_landmarks(b: &Batch, land: &dyn Land, tile: (i32, i32), mode: LightMode) {
    let here = |x: f64, z: f64| tile == tile_of(x, z);
    let pen = |x: f64, z: f64| Pen { b, y: pavement(land, x, z), mode };
    if here(PEACE.0, PEACE.1) {
        ground(b, land, &PLAZA, [0xe4dcd2, 0xd3cbc3]);
        peace_gate(&pen(PEACE.0, PEACE.1));
        columns(b, land);
    }
    if here(CAMPUS.0, CAMPUS.1) {
        campus_gate(&pen(CAMPUS.0, CAMPUS.1));
    }
    if here(PARK.0, PARK.1) {
        ground(b, land, &FORECOURT, [0xcb9d8f, 0x938f90]);
    }
}

/// Paving in slabs of 3 m that follow the terrain, cut along the outline and
/// halved until they clear the streets.
pub(super) fn ground(b: &Batch, land: &dyn Land, area: &[Point], tones: [u32; 2]) {
    street_materials(&b.kit);
    // Darker bands cross the paving.
    ground_by(land, area, &mut |corners, band| paved(b, RED_BLOCK.0, corners, tones[band as usize]));
}
/// Lays triangles over an area and tells whether each belongs to a band. The
/// steps of an exit stay open.
pub(super) fn ground_by(land: &dyn Land, area: &[Point], lay: &mut dyn FnMut([Vector3; 3], bool)) {
    const SIZE: f64 = 3.;
    let free = |x: f64, z: f64| !land.water(x, z) && !land.paving(x, z).is_finite() && !at_entrance(x, z, 0.1);
    let from = |axis: usize| js::floor(js::min_of(area.iter().map(|p| p[axis])) / SIZE);
    let to = |axis: usize| js::ceil(js::max_of(area.iter().map(|p| p[axis])) / SIZE);
    for ear in ears(area) {
        for i in js::range(from(0), to(0)) {
            for j in js::range(from(1), to(1)) {
                let band = i % 6. == 0. || j % 6. == 0.;
                let mut left = vec![(i * SIZE, j * SIZE, SIZE)];
                while let Some((x, z, size)) = left.pop() {
                    let slab = cut([[x, z], [x + size, z], [x + size, z + size], [x, z + size]], &ear);
                    if slab.len() < 3 {
                        continue;
                    }
                    let half = size / 2.;
                    let open = slab.iter().filter(|p| free(p[0], p[1])).count();
                    if open < slab.len() || !free(x + half, z + half) {
                        if size > 0.5 {
                            left.extend([(x, z, half), (x + half, z, half), (x, z + half, half), (x + half, z + half, half)]);
                        }
                        continue;
                    }
                    let at = |p: Point| v3(p[0], pavement(land, p[0], p[1]) + 0.1, p[1]);
                    for k in 2..slab.len() {
                        lay([at(slab[0]), at(slab[k - 1]), at(slab[k])], band);
                    }
                }
            }
        }
    }
}
pub(super) fn ears(area: &[Point]) -> Vec<[Point; 3]> {
    let mut plan = area.iter().map(|p| v2(p[0], p[1])).collect();
    triangulate_shape(&mut plan, &mut []).into_iter().map(|t| t.map(|i| area[i])).collect()
}
/// The part of a slab inside a triangle.
pub(super) fn cut(slab: [Point; 4], ear: &[Point; 3]) -> Vec<Point> {
    let side = |a: Point, b: Point, p: Point| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let turn = if side(ear[0], ear[1], ear[2]) < 0. { -1. } else { 1. };
    let mut out = slab.to_vec();
    for i in 0..3 {
        let (a, b) = (ear[i], ear[(i + 1) % 3]);
        let old = std::mem::take(&mut out);
        for (k, &p) in old.iter().enumerate() {
            let q = old[(k + 1) % old.len()];
            let (s, t) = (side(a, b, p) * turn, side(a, b, q) * turn);
            if s >= 0. {
                out.push(p);
            }
            if (s > 0. && t < 0.) || (s < 0. && t > 0.) {
                let f = s / (s - t);
                out.push([p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f]);
            }
        }
    }
    out
}

/// Two striped granite piers 12.6 m apart, with painted wings that reach 31 m
/// to each side and rise towards their edges.
fn peace_gate(d: &Pen) {
    let at = axes(PEACE.0, PEACE.1, PEACE.2);
    let s = Site { d, at };
    let (top, low, tip) = (24.4, 14.3, 31.);
    for k in SIDES {
        // Pier with cut corners, in courses of pale and dark stone.
        let (u0, u1, v, cut) = (3.6, 9.1, 7.4, 1.3);
        let plan: [Spot; 8] = [
            [u0 + cut, -v], [u1 - cut, -v], [u1, -v + cut * 1.6], [u1, v - cut * 1.6],
            [u1 - cut, v], [u0 + cut, v], [u0, v - cut * 1.6], [u0, -v + cut * 1.6],
        ];
        let course = 0.42;
        let n = js::ceil((top + 1.) / course);
        let plan = turn(plan.iter().map(|p| at(k * p[0], p[1])).collect());
        for (_, p, q) in sides(&plan) {
            for j in js::range(0., n) {
                let y = j * course - 1.;
                d.wall(p, q, y, js::min(top, y + course), if j % 2. == 0. { 0xb7b5b0 } else { 0x74757a }, 0.);
            }
        }
        // Service recess and the door on the inner side.
        s.block([k * u0, -2.6, 0.12, 1.1], 0., 2.3, 0x4a4643);
        // Rim of the wing, and the painted faces below it.
        s.capped([k * (u1 + tip) / 2., 0., tip - u1, 37.], top - 0.7, top, 0xe7e6e1, 0xc9c8c3);
        let edge = top - 0.7;
        let rim = |u: f64, v: f64| d.at(at(k * u, v), edge);
        let foot = |u: f64, v: f64| d.at(at(k * u, v), low);
        let (inner, end, deep, half) = (u1 - 0.1, 19., 7.2, 18.5);
        painted(d, [foot(inner, deep), foot(end, deep), rim(tip, half), rim(inner, half)], 1. + k);
        painted(d, [foot(inner, -deep), foot(end, -deep), rim(tip, -half), rim(inner, -half)], 4. + k);
        painted(d, [foot(end, -deep), foot(end, deep), rim(tip, half), rim(tip, -half)], 7. + k);
        painted(d, [foot(inner, -deep), foot(inner, deep), foot(end, deep), foot(end, -deep)], 10. + k);
        painted(d, [foot(inner, -deep), foot(inner, deep), rim(inner, half), rim(inner, -half)], 13. + k);
    }
    // Beam between the piers with three painted discs above it.
    s.block([0., 0., 7.4, 1.4], 16., 16.8, 0xcac8c2);
    for (i, tone) in [0x9c4036, 0x8f8c4a, 0x3c5f8c].into_iter().enumerate() {
        let u = (i as f64 - 1.) * 2.3;
        d.b.rod(Mat::PAINT, d.at(at(u, -0.25), 18.1), d.at(at(u, 0.25), 18.1), 1.1, tone, 0.);
        d.b.rod(Mat::PAINT, d.at(at(u, -0.3), 18.1), d.at(at(u, 0.3), 18.1), 0.45, 0xe3dcc8, 0.);
    }
    // The flame below the gate on its stone base.
    s.block([0., 0., 4., 4.], -1., 0.35, 0xb4b1aa);
    s.block([0., 0., 1.3, 1.3], 0.35, 1.5, 0x8d8a84);
}
/// A sloping face with the colours of the mural: a blue figure trailing curved
/// feathers over a red ground, with cream clouds and lines of green and ochre.
fn painted(d: &Pen, [a, b, c, e]: [crate::geom::Vector3; 4], seed: f64) {
    let (n, m) = (44., 22.);
    let point = |i: f64, j: f64| {
        let (s, t) = (i / n, j / m);
        let mix = |a: f64, b: f64, c: f64, e: f64| (a * (1. - s) + b * s) * (1. - t) + (e * (1. - s) + c * s) * t;
        v3(mix(a.x, b.x, c.x, e.x), mix(a.y, b.y, c.y, e.y), mix(a.z, b.z, c.z, e.z))
    };
    for i in js::range(0., n) {
        for j in js::range(0., m) {
            // The plane is bent before it is divided, so that every edge curves.
            let (u, v) = ((i + 0.5) / n * 2. - 1., (j + 0.5) / m * 2. - 1.);
            let s = u + 0.24 * js::sin(v * 2.6 + seed);
            let t = v + 0.3 * js::sin(u * 3.1 - seed * 0.7);
            let far = js::hypot(&[s * 1.5, t]);
            let turn = js::atan2(t, s * 1.5);
            let plume = js::sin(turn * 5. + far * 6. + seed);
            let cloud = js::sin(s * 5.2 + 1.8 * js::sin(t * 3.4 + seed));
            let tone = if far < 0.2 {
                0xc3b795
            } else if far < 0.44 + 0.2 * plume {
                if plume > 0.55 { 0x3c5c93 } else { 0x2b4376 }
            } else if far < 0.52 + 0.22 * plume {
                0xc9bd9b
            } else if far < 0.6 + 0.24 * plume {
                0x3f7463
            } else if cloud > 0.9 {
                0xc6b88f
            } else if cloud < -0.93 {
                0xb0803a
            } else if cloud > 0.3 {
                0xa03a2c
            } else {
                0x8f3127
            };
            d.b.quad(Mat::PAINT, point(i, j), point(i + 1., j), point(i + 1., j + 1.), point(i, j + 1.), tone, 1.);
        }
    }
}
/// Rows of concrete columns with a mask at the head of each, facing inwards.
fn columns(b: &Batch, land: &dyn Land) {
    let round = |x: f64, y: f64, z: f64, r: f64, h: f64, tone: u32| {
        b.rod(Mat::CEMENT, v3(x, y, z), v3(x, y + h, z), r, tone, 0.);
    };
    for (row, [x, z]) in ROWS.into_iter().enumerate() {
        let side = if row == 0 { 1. } else { -1. };
        for i in 0..COLUMNS {
            let (x, z) = (x + PITCH[0] * i as f64, z + PITCH[1] * i as f64);
            let y = pavement(land, x, z);
            round(x, y - 0.4, z, 0.72, 0.7, 0xb1aea6);
            round(x, y + 0.3, z, 0.46, 3.9, 0xcbc7be);
            for h in [1.6, 2.9] {
                round(x, y + h, z, 0.5, 0.1, 0xb4b0a8);
            }
            round(x, y + 4.2, z, 0.56, 0.22, 0xb4b0a8);
            // Mask on its block, turned to the axis of the space.
            let (u, v) = (0.342 * side, 0.94 * side);
            let yaw = js::atan2(u, v);
            let tone = [0xb98f63, 0xa96c4c, 0xc7b08a, 0x8f6a4a][(i * 3 + row) % 4];
            b.block(Mat::CEMENT, x, y + 4.95, z, 0.7, 1.05, 0.6, 0xb9b5ac, yaw);
            // Short beams that cross below the mask.
            b.block(Mat::PAINT, x, y + 3.95, z, 1.9, 0.12, 0.16, 0x4a4540, yaw);
            b.block(Mat::PAINT, x, y + 3.85, z, 1.9, 0.1, 0.15, 0xd6cfbe, yaw);
            for (w, h, out) in [(0.92, 0.7, 0.34), (0.74, 1.08, 0.38), (0.4, 0.34, 0.46)] {
                b.block(Mat::PAINT, x + u * out, y + 4.95, z + v * out, w, h, 0.14, tone, yaw);
            }
        }
    }
}

/// The main gate of the park: five bays under a teal roof, the outer two
/// closed, with a balcony round the upper storey.
fn park_gate(d: &Pen, _: &[Spot]) {
    let at = axes(8691.8, 1843.2, -2.024);
    let s = Site { d, at };
    let (w, l, deck, eave) = (23.4, 9.4, 4.6, 8.7);
    let line = |i: f64| (i / 5. - 0.5) * w;
    for i in js::range_to(0., 5.) {
        for v in [-1., 0., 1.] {
            s.block([line(i), v * l / 2., 0.62, 0.62], -0.6, eave - 0.5, RED);
        }
    }
    for k in SIDES {
        // Closed bays with pale panels on a stone foot.
        let u = k * w * 0.4;
        s.block([u, 0., w / 5. - 0.5, l - 0.5], 0.5, deck, 0xd9d1b3);
        s.block([u, 0., w / 5. - 0.4, l - 0.3], -0.6, 0.5, 0xa9a59b);
        for v in SIDES {
            for j in SIDES {
                s.block([u + j * 1., v * (l / 2. - 0.22), 1.6, 0.06], 0.9, deck - 0.5, 0xe6dfc6);
            }
        }
        // Painted beams over the open bays, front and back.
        let v = k * l / 2.;
        s.block([0., v, w, 0.34], deck - 0.85, deck - 0.15, 0x2f6f66);
        for i in js::range(0., 15.) {
            let u = (i + 0.5) / 15. * w - w / 2.;
            s.block([u, v, 0.55, 0.38], deck - 0.72, deck - 0.3, [0x9a5040, 0x3a5c80, 0xa58a50][i as usize % 3]);
        }
        // Rail round the balcony with a row of pale panels.
        let out = v + k * 1.5;
        let wide = w + 3.4;
        s.block([0., out, wide, 0.12], deck + 0.1, deck + 0.24, RED);
        s.block([0., out, wide, 0.08], deck + 0.24, deck + 0.72, 0x9c3f33);
        s.block([0., out, wide, 0.12], deck + 1.2, deck + 1.32, 0x9c3f33);
        for i in js::range(0., 21.) {
            let u = ((i + 0.5) / 21. - 0.5) * wide;
            s.block([u, out, 0.86, 0.11], deck + 0.32, deck + 0.63, 0xd9dccb);
            s.block([u - wide / 42., out, 0.1, 0.1], deck + 0.24, deck + 1.25, 0x9c3f33);
        }
        let side = k * (w / 2. + 1.7);
        s.block([side, 0., 0.08, l + 3.], deck + 0.24, deck + 0.72, 0x9c3f33);
        s.block([side, 0., 0.12, l + 3.], deck + 1.2, deck + 1.32, 0x9c3f33);
        // Shutters between the columns of the upper storey.
        for i in js::range(0., 5.) {
            let u = (line(i) + line(i + 1.)) / 2.;
            let wide = w / 5. - 1.1;
            s.block([u, k * (l / 2. - 0.1), wide, 0.1], deck + 0.9, eave - 1.3, 0x1f7a68);
            for j in js::range(1., 6.) {
                s.block([u + (j / 6. - 0.5) * wide, k * (l / 2. - 0.04), 0.07, 0.06], deck + 0.9, eave - 1.3, 0x14564a);
            }
        }
        s.block([0., v, w + 0.4, 0.5], eave - 1.2, eave - 0.2, 0x2f6a5a);
    }
    s.block([0., 0., w + 3.4, l + 3.], deck - 0.15, deck + 0.1, 0x5e3a30);
    s.block([0., 0., w - 0.4, l - 0.5], deck + 0.1, eave - 0.2, 0xb08945);
    // Board under the eaves, without its letters.
    s.block([0., l / 2. + 0.5, 3.2, 0.16], eave - 1.25, eave - 0.25, 0x23211f);
    roof(&s, [17.2, 8.6], 9., eave, 3.9, 1.7, TEAL);
    ridge(&s, 9., eave + 3.7, 0xb9b39f, 0x2f5d62);
}
/// A hipped roof whose eaves rise in one long curve towards the corners, with
/// rows of tiles down the slopes and a raised line along each hip.
fn roof<A: Fn(f64, f64) -> Spot>(
    s: &Site<A>,
    [half_u, half_v]: [f64; 2],
    ridge: f64,
    eave: f64,
    rise: f64,
    lift: f64,
    [tiles, shade, rafters, edge, hip]: [u32; 5],
) {
    let (n, m) = (64., 12.);
    let b = s.d.b;
    let height = |u: f64, v: f64| {
        let (a, c) = (js::abs(u) / half_u, js::abs(v) / half_v);
        let t = js::max(0., js::min(1., js::min((half_u - js::abs(u)) / (half_u - ridge), 1. - c)));
        eave + rise * js::pow(t, 1.35) + lift * js::pow(a, 3.) * js::pow(c, 2.)
    };
    let place = |i: f64, j: f64| (half_u * (2. * i / n - 1.), half_v * (2. * j / m - 1.));
    let at = |u: f64, v: f64, y: f64| s.d.at((s.at)(u, v), y);
    let top = |i: f64, j: f64| {
        let (u, v) = place(i, j);
        at(u, v, height(u, v))
    };
    // The rafters follow the curve of the eaves and meet the walls below them.
    let under = |i: f64, j: f64| {
        let (u, v) = place(i, j);
        at(u, v, js::min(eave + 0.2, height(u, v)) - 0.34 + js::max(0., height(u, v) - eave) * 0.3)
    };
    for i in js::range(0., n) {
        for j in js::range(0., m) {
            // On the end slopes the rows run the other way.
            let (u, v) = place(i + 0.5, j + 0.5);
            let end = (half_u - js::abs(u)) / (half_u - ridge) < 1. - js::abs(v) / half_v;
            let row = if end { j } else { i };
            let tone = if row % 2. == 0. { tiles } else { shade };
            b.quad(Mat::BASE, top(i, j), top(i + 1., j), top(i + 1., j + 1.), top(i, j + 1.), tone, 2.);
            if !(9. ..n - 9.).contains(&i) || !(2. ..m - 2.).contains(&j) {
                b.quad(Mat::PAINT, under(i, j), under(i + 1., j), under(i + 1., j + 1.), under(i, j + 1.), rafters, 1.);
            }
        }
    }
    for j in [0., m] {
        for i in js::range(0., n) {
            b.quad(Mat::PAINT, top(i, j), top(i + 1., j), under(i + 1., j), under(i, j), edge, 1.);
        }
    }
    for i in [0., n] {
        for j in js::range(0., m) {
            b.quad(Mat::PAINT, top(i, j), top(i, j + 1.), under(i, j + 1.), under(i, j), edge, 1.);
        }
    }
    for k in SIDES {
        for e in SIDES {
            let point = |f: f64| {
                let (u, v) = (k * (ridge + (half_u - ridge) * f), e * half_v * f);
                at(u, v, height(u, v) + 0.12)
            };
            for i in js::range(0., 10.) {
                b.rod(Mat::PAINT, point(i / 10.), point((i + 1.) / 10.), 0.2, hip, 0.);
            }
        }
    }
}
/// A plastered ridge with an ornament at both ends.
fn ridge<A: Fn(f64, f64) -> Spot>(s: &Site<A>, half: f64, y: f64, plaster: u32, tip: u32) {
    s.block([0., 0., half * 2., 0.42], y, y + 0.65, plaster);
    for k in SIDES {
        s.block([k * (half + 0.1), 0., 0.5, 0.6], y, y + 1.25, tip);
    }
}

/// The gate of the university: three bays of maroon columns under a dark roof,
/// with a low lodge on either side.
fn campus_gate(d: &Pen) {
    let at = axes(CAMPUS.0, CAMPUS.1, CAMPUS.2);
    let s = Site { d, at };
    let eave = 8.1;
    for u in [-6.8, -3.1, 3.1, 6.8] {
        for v in [-2.8, 0., 2.8] {
            s.block([u, v, 0.98, 0.98], -0.6, 0.28, 0x9a958c);
            s.block([u, v, 0.7, 0.7], 0.28, 5.6, MAROON);
        }
    }
    for v in [-2.8, 2.8] {
        // Two painted beams with a frieze between them.
        s.block([0., v, 14.6, 0.42], 5., 5.7, 0x3b6b4d);
        s.block([0., v, 14.2, 0.24], 5.7, 6.3, 0x6f3a2d);
        s.block([0., v, 14.8, 0.5], 6.3, 7.5, 0x3f7352);
        for u in [-6.8, -3.1, 3.1, 6.8] {
            for k in SIDES {
                for (j, tone) in [0x9c5442, 0x3d5f82, 0xa98f55].into_iter().enumerate() {
                    let u = u + k * (0.45 + 0.3 * j as f64);
                    s.block([u, v, 0.26, 0.54], 6.4, 7.4, tone);
                    s.block([u, v, 0.26, 0.46], 5.08, 5.62, tone);
                }
            }
        }
        s.block([0., v, 15.2, 0.7], 7.5, eave, 0x46614c);
    }
    for u in [-6.8, 6.8] {
        s.block([u, 0., 0.4, 5.6], 5., 7.5, 0x3f7352);
    }
    // Ceiling, the leaves of the open middle bay and the board.
    s.block([0., 0., 14.6, 6.], eave - 0.15, eave, 0x44594a);
    for k in SIDES {
        s.block([k * 2.85, -1.4, 0.12, 2.4], 0.1, 4.6, 0x46302c);
    }
    s.block([0., 3.3, 4.6, 0.18], 5.7, 6.75, 0x54211d);
    roof(&s, [11.6, 6.4], 5.7, eave, 3.2, 1.5, SLATE);
    ridge(&s, 5.7, eave + 3., 0x777a7b, 0x33383b);
    for k in SIDES {
        // Lodges behind a stone foot, joined to the wall of the grounds.
        let u = k * 10.;
        s.block([u, -0.6, 4.4, 3.2], -0.6, 1., 0x6f7274);
        s.block([u, -0.6, 4.2, 3.], 1., 2.7, 0xb59a78);
        s.block([u, 0.95, 3., 0.08], 1.2, 2.3, 0x39454a);
        s.capped([u, -0.6, 5., 3.8], 2.7, 3.2, 0x3f7352, SLATE[0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tile_of_every_landmark_is_built() {
        assert_eq!(tile_of(PEACE.0, PEACE.1), (68, 30));
        assert!([(68, 30), tile_of(CAMPUS.0, CAMPUS.1), tile_of(PARK.0, PARK.1)].into_iter().all(has_landmark));
        assert!(!has_landmark((0, 0)));
    }
    #[test]
    fn slabs_cover_the_paving_up_to_its_outline() {
        let area = |p: &[Point]| {
            let n = p.len();
            (0..n).map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1]).sum::<f64>().abs() / 2.
        };
        for plan in [&PLAZA[..], &FORECOURT[..]] {
            let mut sum = 0.;
            for ear in ears(plan) {
                for i in 0..70 {
                    for j in 0..60 {
                        let (x, z) = (plan[0][0] - 24. + i as f64 * 3., plan[0][1] - 60. + j as f64 * 3.);
                        sum += area(&cut([[x, z], [x + 3., z], [x + 3., z + 3.], [x, z + 3.]], &ear));
                    }
                }
            }
            assert!((sum - area(plan)).abs() < 0.01 * area(plan), "{sum} of {}", area(plan));
        }
    }
}
