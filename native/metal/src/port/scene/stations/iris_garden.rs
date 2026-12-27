//! `src/scene/stations/iris-garden.ts`.
use super::iris_garden_map::*;
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::avenue_trees;
use crate::scene::flora;
use crate::scene::props::trees_kr::Species;
use crate::scene::clearance::Clearance;
use crate::scene::geometry::*;
use crate::scene::land::Land;
use crate::scene::platform_finish::{OPEN_PAVING, finish_materials};
use crate::scene::seoul_facades::{CROWNS, FOLIAGE, tree};
use crate::scene::seoul_landmarks::pavement;

// Seoul Iris Garden, east of Dobongsan station. Paths, ponds and the park
// edge follow the map; hedge, tree and boardwalk sizes are estimates from
// the April aerial and ground photographs.

/// Sides of a line, or of a closed ring from the last point to the first.
fn sides(line: Line, closed: bool) -> impl Iterator<Item = ([f64; 2], [f64; 2])> {
    let last = closed.then(|| (line[line.len() - 1], line[0]));
    last.into_iter().chain(line.windows(2).map(|p| (p[0], p[1])))
}
fn away(line: Line, x: f64, z: f64, closed: bool) -> f64 {
    sides(line, closed).fold(f64::INFINITY, |r, ([a, b], [c, d])| {
        let (dx, dz) = (c - a, d - b);
        let square = dx * dx + dz * dz;
        let square = if square == 0. { 1. } else { square };
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / square));
        js::min(r, js::hypot(&[x - a - t * dx, z - b - t * dz]))
    })
}
fn clear_of_walks(x: f64, z: f64, r: f64) -> bool {
    WALKS.iter().all(|p| away(p.line, x, z, false) > r + p.width / 2.)
        && DECKS.iter().all(|p| away(p, x, z, false) > r + 1.1)
        && PLAZAS.iter().all(|p| !within(p, x, z))
        && [FOOTBRIDGE, STAIRS].iter().all(|p| away(p, x, z, false) > r + 1.4)
}
fn clear_of_ponds(x: f64, z: f64, r: f64) -> bool {
    PONDS.iter().all(|p| !within(p, x, z) && away(p, x, z, true) > r)
}

/// Short pieces, so that a strip bends with the ground it lies on.
fn pieces(line: Line, step: f64, closed: bool, mut put: impl FnMut([f64; 2], [f64; 2])) {
    for ([a, b], [c, d]) in sides(line, closed) {
        let n = js::max(1., js::ceil(js::hypot(&[c - a, d - b]) / step));
        for k in js::range(0., n) {
            let at = |k: f64| [a + (c - a) * k / n, b + (d - b) * k / n];
            put(at(k), at(k + 1.));
        }
    }
}
/// Middle, length and direction of a piece.
fn along([x, z]: [f64; 2], [u, v]: [f64; 2]) -> (f64, f64, f64, f64) {
    ((x + u) / 2., (z + v) / 2., js::hypot(&[u - x, v - z]), js::atan2(u - x, v - z))
}

const RAIL: u32 = 0xc7cbca;
const CONCRETE: u32 = 0xa9aba8;
/// Concrete slab with a railing on either side.
fn slab(b: &Batch, a: Vector3, c: Vector3, width: f64, depth: f64) {
    let l = js::hypot(&[c.x - a.x, c.z - a.z]);
    let l = if l == 0. { 1. } else { l };
    let dx = (c.z - a.z) / l * width / 2.;
    let dz = (a.x - c.x) / l * width / 2.;
    let side = |s: f64, p: Vector3, y: f64| v3(p.x + s * dx, p.y + y, p.z + s * dz);
    b.quad(Mat::CEMENT, side(1., a, 0.), side(-1., a, 0.), side(-1., c, 0.), side(1., c, 0.), CONCRETE, 2.4);
    b.quad(Mat::CEMENT, side(-1., a, -depth), side(1., a, -depth), side(1., c, -depth), side(-1., c, -depth), 0x7b7d7a, 2.4);
    b.quad(Mat::CEMENT, side(-1., a, 0.), side(-1., a, -depth), side(-1., c, -depth), side(-1., c, 0.), CONCRETE, 2.4);
    b.quad(Mat::CEMENT, side(1., c, 0.), side(1., c, -depth), side(1., a, -depth), side(1., a, 0.), CONCRETE, 2.4);
    for s in [-1., 1.] {
        for h in [0.12, 0.6, 1.1] {
            b.rod(Mat::STEEL, side(s * 0.94, a, h), side(s * 0.94, c, h), 0.028, RAIL, 0.056);
        }
        let n = js::max(1., js::round(l / 2.));
        for k in js::range_to(0., n) {
            let p = side(s * 0.94, *a.clone().lerp(c, k / n), 0.);
            b.rod(Mat::STEEL, p, v3(p.x, p.y + 1.1, p.z), 0.032, RAIL, 0.064);
        }
    }
}

// The lift tower at the south walk and the level bridge from it to the
// hillside above the tunnel mouth. The deck height is an estimate from the
// ground at the far end, which the photographs show it meeting.
fn crossing(b: &Batch, land: &dyn Land) {
    let &[[x, z], mid, end] = FOOTBRIDGE else { unreachable!("three points") };
    let deck = js::max(40.4, pavement(land, end[0], end[1]) + 0.12);
    let teal = 0x3f7f78;
    slab(b, v3(x, deck, z), v3(mid[0], deck, mid[1]), 2.6, 0.7);
    slab(b, v3(mid[0], deck, mid[1]), v3(end[0], deck, end[1]), 2.6, 0.7);
    let px = x + (mid[0] - x) * 0.42;
    let pz = z + (mid[1] - z) * 0.42;
    let foot = pavement(land, px, pz) - 0.4;
    b.block(Mat::CEMENT, px, (foot + deck - 0.7) / 2., pz, 0.9, deck - 0.7 - foot, 0.9, CONCRETE, 0.63);
    // Stairs fall evenly over their mapped length.
    let mut run = vec![0.];
    for p in STAIRS.windows(2) {
        run.push(run[run.len() - 1] + js::hypot(&[p[1][0] - p[0][0], p[1][1] - p[0][1]]));
    }
    let last = STAIRS[STAIRS.len() - 1];
    let low = pavement(land, last[0], last[1]) + 0.08;
    let step = |k: usize| v3(STAIRS[k][0], deck + (low - deck) * run[k] / run[run.len() - 1], STAIRS[k][1]);
    for k in 1..STAIRS.len() {
        slab(b, step(k - 1), step(k), 1.5, 0.28);
        let p = step(k);
        let y = pavement(land, p.x, p.z) - 0.4;
        if p.y - y > 1.2 {
            b.block(Mat::STEEL, p.x, (y + p.y - 0.28) / 2., p.z, 0.2, p.y - 0.28 - y, 0.2, 0x8c918f, 0.);
        }
    }
    // Glazed shaft in a teal frame under a white cap.
    let yaw = js::atan2(mid[0] - x, mid[1] - z);
    let (c, n) = (js::cos(yaw), js::sin(yaw));
    let (cx, cz) = (x - 2.1 * n, z - 2.1 * c);
    let base = pavement(land, cx, cz) - 0.3;
    let top = deck + 3.5;
    b.block(Mat::GLASS, cx, (base + top) / 2., cz, 2.5, top - base, 2.5, 0x8fc4bd, yaw);
    b.block(Mat::BASE, cx, (base + top) / 2., cz, 1.1, top - base, 1.1, 0x5b6f6c, yaw);
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            let (px, pz) = (cx + 1.25 * (s * c + t * n), cz + 1.25 * (t * c - s * n));
            b.block(Mat::BASE, px, (base + top) / 2., pz, 0.18, top - base, 0.18, teal, yaw);
        }
    }
    for y in js::upto(base + 0.4, top, 2.4) {
        b.block(Mat::BASE, cx, y, cz, 2.62, 0.14, 2.62, teal, yaw);
    }
    b.block(Mat::BASE, cx, top + 0.2, cz, 3., 0.42, 3., 0xe9ebe8, yaw);
}

/// One 250 m tile of the garden.
struct Tile<'a> {
    b: &'a Batch,
    land: &'a dyn Land,
    west: f64,
    north: f64,
}
impl Tile<'_> {
    fn mine(&self, x: f64, z: f64) -> bool {
        x >= self.west && x < self.west + 250. && z >= self.north && z < self.north + 250.
    }
    fn at(&self, x: f64, z: f64, h: f64) -> Vector3 {
        v3(x, pavement(self.land, x, z) + h, z)
    }
    fn strip(&self, line: Line, width: f64, h: f64, color: u32, closed: bool) {
        pieces(line, 6., closed, |[x, z], [u, v]| self.slip([x, z], [u, v], width, h, color));
    }
    fn slip(&self, [x, z]: [f64; 2], [u, v]: [f64; 2], width: f64, h: f64, color: u32) {
        let (cx, cz) = ((x + u) / 2., (z + v) / 2.);
        if !self.mine(cx, cz) || PONDS.iter().any(|p| within(p, cx, cz)) {
            return;
        }
        let l = js::hypot(&[u - x, v - z]);
        let l = if l == 0. { 1. } else { l };
        let (dx, dz) = ((v - z) / l * width / 2., (x - u) / l * width / 2.);
        // Overlap by a hand so the bends do not open.
        let (ex, ez) = ((u - x) / l * 0.12 * width, (v - z) / l * 0.12 * width);
        self.b.quad(
            OPEN_PAVING,
            self.at(x - ex + dx, z - ez + dz, h),
            self.at(x - ex - dx, z - ez - dz, h),
            self.at(u + ex - dx, v + ez - dz, h),
            self.at(u + ex + dx, v + ez + dz, h),
            color,
            2.4,
        );
    }
    fn hedge(&self, line: Line, color: u32, w: f64, h: f64, closed: bool) {
        pieces(line, 5., closed, |p, q| {
            let (cx, cz, l, yaw) = along(p, q);
            if !self.mine(cx, cz) || !clear_of_walks(cx, cz, 0.2) || !clear_of_ponds(cx, cz, 0.3) {
                return;
            }
            if self.b.kit.has(avenue_trees::WOOD) && color == 0x66752f {
                flora::hedge(self.b, flora::Shrub::Boxwood, v3(cx, pavement(self.land, cx, cz) - 0.06, cz), yaw + js::PI / 2., [l + w * 0.4, h + 0.12, w], true);
                return;
            }
            let y = pavement(self.land, cx, cz) + h / 2. - 0.06;
            self.b.block(Mat::RUBBER, cx, y, cz, w, h + 0.12, l + w * 0.4, color, yaw);
        });
    }
    /// Level at `y`, or laid on the ground without one.
    fn flat(&self, key: Mat, ring: Line, y: Option<f64>, h: f64, color: u32) {
        let mut shape: Vec<_> = ring.iter().map(|&[x, z]| v2(x, z)).collect();
        for [p, q, r] in triangulate_shape(&mut shape, &mut []) {
            let [a, b, c] = [p, r, q].map(|i| {
                let [x, z] = ring[i];
                y.map_or_else(|| self.at(x, z, h), |y| v3(x, y, z))
            });
            self.b.quad(key, a, b, c, c, color, 2.4);
        }
    }
    fn paths(&self) {
        for (n, &Walk { line, width, color }) in WALKS.iter().enumerate() {
            self.strip(line, width, 0.05 + (n % 4) as f64 * 0.006, color, false);
        }
        let pale = 0xe0d7c9;
        for ring in PLAZAS {
            if self.mine(ring[0][0], ring[0][1]) {
                self.flat(OPEN_PAVING, ring, None, 0.075, 0xc99a88);
            }
            self.strip(ring, 0.7, 0.09, pale, true);
        }
        // The gate plaza has seven white rays from its centre.
        for k in js::range(0., 7.) {
            let a = k * PI * 2. / 7.;
            let (c, n) = (js::cos(a), js::sin(a));
            let from = [6274.5 + c * 2., -13708.5 + n * 2.];
            let to = [6274.5 + c * 10.6, -13708.5 + n * 10.6];
            let [dx, dz] = [to[0] - from[0], to[1] - from[1]];
            let parts = js::max(1., js::ceil(js::hypot(&[dx, dz]) / 6.));
            for k in js::range(0., parts) {
                let at = |k: f64| [from[0] + dx * k / parts, from[1] + dz * k / parts];
                self.slip(at(k), at(k + 1.), 0.6, 0.09, pale);
            }
        }
    }
    fn pond(&self, pond: Line) {
        let b = self.b;
        // The ground is a 32 m mesh. Hold the sheet just above its highest
        // point inside the bank and close the rim with stones.
        let level = js::max_of(pond.iter().map(|&[x, z]| pavement(self.land, x, z))) + 0.05;
        if self.mine(pond[0][0], pond[0][1]) {
            self.flat(Mat::CHROME, pond, Some(level), 0., 0x93a59f);
        }
        // The avenue crosses the narrows on a level slab.
        for &Walk { line, width, color } in WALKS.iter().filter(|w| w.width > 5.) {
            pieces(line, 3., false, |p, q| {
                let (cx, cz, l, yaw) = along(p, q);
                if self.mine(cx, cz) && within(pond, cx, cz) {
                    b.block(Mat::CEMENT, cx, level - 0.1, cz, width + 0.5, 0.5, l + 1.6, color, yaw);
                }
            });
        }
        let rng = random(js::round(pond[0][0] * 7. - pond[0][1]));
        pieces(pond, 2.6, true, |[x, z], [u, v]| {
            let s = 0.55 + rng.next() * 0.5;
            let (cx, cz, long, yaw) = along([x, z], [u, v]);
            let y = pavement(self.land, cx, cz);
            if self.mine(cx, cz) {
                let color = if rng.next() < 0.5 { 0x8d8a80 } else { 0x77806a };
                let (middle, height) = ((y - 0.4 + level + 0.12) / 2., level + 0.52 - y);
                b.block(Mat::STONE, cx, middle, cz, s + 0.35, height, long + 0.3, color, yaw + rng.next() * 0.3 - 0.15);
            }
            // Irises and reeds stand in the shallows, thicker on some banks.
            let (dx, dz) = (v - z, x - u);
            let l = js::hypot(&[dx, dz]);
            let l = if l == 0. { 1. } else { l };
            let side = if within(pond, cx + dx / l * 0.5, cz + dz / l * 0.5) { 1. } else { -1. };
            let thick = if js::sin(cx * 0.11) + js::sin(cz * 0.09) > -0.2 { 0.85 } else { 0.25 };
            for k in [0., 1.] {
                let d = (1.1 + k * 1.3 + rng.next() * 0.7) * side / l;
                let (px, pz) = (cx + dx * d, cz + dz * d);
                if rng.next() < thick && self.mine(px, pz) && within(pond, px, pz) {
                    let (w, h, l) = (0.7 + rng.next() * 0.8, 0.5 + rng.next() * 0.35, 1.3 + rng.next() * 1.3);
                    let color = if rng.next() < 0.5 { 0x6d8439 } else { 0x82934a };
                    b.block(crate::scene::season::turf(b, Mat::RUBBER), px, level + 0.24, pz, w, h, l, color, rng.next() * 3.);
                }
            }
        });
    }
    fn boardwalk(&self, line: Line) {
        let (b, timber) = (self.b, 0x5a4638);
        let top = js::max_of(line.iter().map(|&[x, z]| pavement(self.land, x, z))) + 0.42;
        pieces(line, 4., false, |p, q| {
            let (cx, cz, l, yaw) = along(p, q);
            if !self.mine(cx, cz) || l < 0.1 {
                return;
            }
            b.block(Mat::BASE, cx, top - 0.09, cz, 2.2, 0.18, l + 0.5, 0x7a6350, yaw);
            for s in [-1., 1.] {
                let (x, z) = (cx + s * 1.04 * js::cos(yaw), cz - s * 1.04 * js::sin(yaw));
                for h in [0.42, 0.72, 1.04] {
                    b.block(Mat::BASE, x, top + h, z, 0.07, 0.07, l + 0.1, timber, yaw);
                }
                b.block(Mat::BASE, x, top - 0.05, z, 0.12, 2.2, 0.12, timber, yaw);
            }
        });
    }
}

/// Tall weeping willows stand every dozen metres or so around the ponds in the
/// aerial photographs, well above the other trees. Two crowns turned apart
/// close the thin curtain of twigs.
fn willows(tile: &Tile, envelope: &Clearance) {
    let (b, land) = (tile.b, tile.land);
    if !b.kit.has(FOLIAGE) {
        return;
    }
    for pond in PONDS {
        let mut run = 6.;
        for ([x0, z0], [x1, z1]) in sides(pond, true) {
            let length = js::hypot(&[x1 - x0, z1 - z0]);
            while run < length {
                let rng = random(js::round(x0 * 31. + z0 * 17. + run * 7.));
                let t = run / length;
                run += 11. + rng.next() * 9.;
                let out = 2.4 + rng.next() * 1.6;
                let (px, pz) = (-(z1 - z0) / length * out, (x1 - x0) / length * out);
                let (x, z) = (x0 + (x1 - x0) * t, z0 + (z1 - z0) * t);
                // The bank is whichever side is not water.
                let Some((x, z)) = [(x + px, z + pz), (x - px, z - pz)]
                    .into_iter()
                    .find(|&(x, z)| clear_of_ponds(x, z, 1.6) && clear_of_walks(x, z, 0.8))
                else {
                    continue;
                };
                let h = 11.5 + rng.next() * 3.5;
                let w = h * 0.95;
                if !tile.mine(x, z)
                    || !land.planting_clear(x, z, w)
                    || land.on_track(x, z, w, w, 0.)
                    || envelope.floor(x, z, w, w, 0.) != f64::NEG_INFINITY
                {
                    continue;
                }
                let y = pavement(land, x, z) - h * 0.03;
                let turn = rng.next() * PI;
                if b.kit.has(avenue_trees::WOOD) {
                    avenue_trees::stand(b, Species::Willow, v3(x, pavement(land, x, z), z), [w, h, 1.], [turn / PI, rng.next()]);
                    continue;
                }
                for (k, color) in [(0., 0xb9c878), (PI / 4., 0xa3b566)] {
                    let mut at = Matrix4::new();
                    at.make_rotation_y(turn + k);
                    at.scale(v3(w, h, w));
                    at.set_position(x, y, z);
                    b.add(&CROWNS[3], FOLIAGE, &at, tint(color, 0.95));
                }
            }
            run -= length;
        }
    }
}

pub fn iris_garden(b: &Batch, land: &dyn Land, i: i32, j: i32, envelope: &Clearance) {
    let (west, north) = (i as f64 * 250., j as f64 * 250.);
    if !iris_tile(west, north, 250.) {
        return;
    }
    // The garden may be drawn before any station.
    finish_materials(&b.kit);
    let tile = Tile { b, land, west, north };
    tile.paths();
    for bed in BEDS {
        let [x, z] = bed.ring[0];
        if tile.mine(x, z) {
            tile.flat(Mat::STONE, bed.ring, None, 0.035, bed.soil);
        }
        tile.hedge(bed.ring, 0x66752f, 0.85, 0.62, true);
        if let Some(bloom) = bed.bloom {
            tile.hedge(bloom, 0xb8478f, 1.7, 0.7, false);
        }
    }
    PONDS.iter().for_each(|pond| tile.pond(pond));
    DECKS.iter().for_each(|line| tile.boardwalk(line));
    if tile.mine(FOOTBRIDGE[0][0], FOOTBRIDGE[0][1]) {
        crossing(b, land);
    }
    willows(&tile, envelope);
    for grove in GROVES {
        let [a, c, u, v] = bounds(grove.ring);
        let pitch = grove.pitch;
        for m in js::range(0., f64::INFINITY).take_while(|m| a + m * pitch < u) {
            for n in js::range(0., f64::INFINITY).take_while(|n| c + n * pitch < v) {
                let rng = random(m * 7919. + n * 104729. + js::round(a * 13. + c));
                let x = a + (m + 0.15 + rng.next() * 0.7) * pitch;
                let z = c + (n + 0.15 + rng.next() * 0.7) * pitch;
                if !within(grove.ring, x, z) {
                    continue;
                }
                let h = grove.height * (0.8 + rng.next() * 0.4);
                let w = h * grove.spread * (0.85 + rng.next() * 0.3);
                // The tree cards need the same clearances as every other planting.
                if tile.mine(x, z)
                    && land.planting_clear(x, z, w)
                    && !land.on_track(x, z, w, w, 0.)
                    && envelope.floor(x, z, w, w, 0.) == f64::NEG_INFINITY
                    && clear_of_walks(x, z, 0.7)
                    && clear_of_ponds(x, z, 0.8)
                {
                    tree(b, x, pavement(land, x, z), z, h, &rng, w, false);
                }
            }
        }
    }
}
