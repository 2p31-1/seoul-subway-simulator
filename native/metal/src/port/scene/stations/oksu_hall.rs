//! The inside of the Line 3 hall at Oksu and of the walkway to the
//! Gyeongui-Jungang Line, laid over the plain shell of oksu_station.rs. Kinds
//! and colours are read off photographs 23365, 23368, 30441, 30442, 32684 and
//! 32685. Pitches, widths and heights are estimates.
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::oksu_station::{HALL_FLOOR, Section, section};
use crate::scene::platform_access::STAIR_HALF;
use crate::scene::platform_finish::{CEILING, CEILING_PITCH, GLOSS_PAVING, ROOF_DECK, TACTILE_TINT, Wall};

const BEIGE: u32 = 0xe6d9c2;
const BROWN: u32 = 0x8a5f43;
const GREEN: u32 = 0x659147;
const METAL: u32 = 0x929b9d;
/// The handrail beside the walkway.
const ORANGE: u32 = 0xb5603c;
const SIDES: [f64; 2] = [-1., 1.];
/// From the floor of the hall to its ceiling, just under the bed of the tracks.
const ROOM: f64 = 2.29;
const FLOOR: f64 = HALL_FLOOR + 0.008;
/// Faces of the tiles, across from the middle of the hall.
const WALL: f64 = 7.69;
/// Along the last piece of the hall, the opening to the walkway and its head.
const DOOR: [f64; 2] = [4.6, 11.75];
const HEAD: f64 = 25.85;
/// From the middle of an opening in the platform: the ceiling of the hall ends
/// here, at the landing of the steps, and the parapet ends beyond the last tread.
pub const BREAK: f64 = -1.24;
const LAST: f64 = 4.5;

/// A plane quad that turns its front to `toward`.
fn pane(b: &Batch, key: Mat, mut corners: [(Vector3, [f64; 2]); 4], color: Color, toward: Vector3) {
    let [p, q, r] = [0, 1, 2].map(|i| corners[i].0);
    let mut normal = q - p;
    normal.cross(r - p);
    let way = toward - p;
    if normal.x * way.x + normal.y * way.y + normal.z * way.z < 0. {
        corners.reverse();
    }
    b.quad_uv(key, corners, color);
}
/// Tactile tiles from one point of the floor to another.
fn guide(b: &Batch, key: Mat, p: Vector3, q: Vector3, wide: f64) {
    let (dx, dz) = (q.x - p.x, q.z - p.z);
    let long = js::hypot(&[dx, dz]);
    let at = |k: f64, o: f64| {
        let e = if k > 0. { q } else { p };
        (v3(e.x + o * wide / 2. * dz / long, e.y, e.z - o * wide / 2. * dx / long), [(o + 1.) / 2. * wide / 0.3, k * long / 0.3])
    };
    pane(b, key, [at(0., -1.), at(0., 1.), at(1., 1.), at(1., -1.)], color(TACTILE_TINT), v3(p.x, p.y + 1., p.z));
}

/// Tiled sides, handrails and the blind end of the steps from a platform of
/// Line 3. `place` takes the distance from the middle of the opening, the offset
/// and the height. The parapet follows the treads, so that the steps are open to
/// the hall.
pub fn stair_flanks(b: &Batch, top: f64, floor: f64, place: impl Fn(f64, f64, f64) -> Vector3) {
    let (key, pitch, tone) = (Wall::Square.material(), Wall::Square.pitch(), tint(BEIGE, 1.35));
    let ceiling = floor + ROOM;
    let rise = (top - floor) / 33.;
    // The second flight, from the landing after nineteen risers.
    let nose = |t: f64| top - 19. * rise - (t - 0.22) / 0.32 * rise;
    let rail = |t: f64| nose(t) + 0.95;
    let lean = 0.22 + (rail(0.22) - ceiling) / rise * 0.32;
    let side = |u: f64, toward: f64, points: [[f64; 2]; 4]| {
        let eye = place(0., toward, ceiling);
        pane(b, key, points.map(|[t, y]| (place(t, u, y), [y / pitch, t / pitch])), tone, eye);
    };
    for s in SIDES {
        let [inner, outer] = [STAIR_HALF - 0.02, STAIR_HALF + 0.08].map(|u| s * u);
        side(inner, 0., [[-7., ceiling], [7., ceiling], [7., top], [-7., top]]);
        for (u, toward) in [(inner, 0.), (outer, s * 4.)] {
            side(u, toward, [[BREAK, floor], [lean, floor], [lean, ceiling], [BREAK, ceiling]]);
            side(u, toward, [[lean, floor], [LAST, floor], [LAST, rail(LAST)], [lean, ceiling]]);
        }
        // The coping, and the end that people walk round.
        let cap = [[lean, ceiling, inner], [LAST, rail(LAST), inner], [LAST, rail(LAST), outer], [lean, ceiling, outer]];
        pane(b, Mat::PAINT, cap.map(|[t, y, u]| (place(t, u, y), [0.; 2])), tint(BEIGE, 1.5), place(LAST, inner, ceiling + 2.));
        let end = [[floor, inner], [floor, outer], [rail(LAST), outer], [rail(LAST), inner]];
        pane(b, key, end.map(|[y, u]| (place(LAST, u, y), [y / pitch, u / pitch])), tone, place(LAST + 2., inner, floor));
        for [t, v, y, h] in [[-6.8, BREAK, top - 0.2 / 0.32 * rise, nose(0.22) + rise], [0.22, LAST - 0.1, nose(0.22), nose(LAST - 0.1)]] {
            let u = s * (STAIR_HALF - 0.08);
            b.rod(Mat::STEEL, place(t, u, y + 0.84), place(v, u, h + 0.84), 0.024, METAL, 0.);
        }
    }
    // The space under the landing is walled off, and a strip hides the edge of
    // the slab above the foot.
    let wide = STAIR_HALF + 0.08;
    let back = [[-wide, floor], [wide, floor], [wide, ceiling], [-wide, ceiling]];
    pane(b, key, back.map(|[u, y]| (place(BREAK, u, y), [y / pitch, u / pitch])), tone, place(-6., 0., floor));
    let front = [[-STAIR_HALF, ceiling], [STAIR_HALF, ceiling], [STAIR_HALF, ceiling + 0.5], [-STAIR_HALF, ceiling + 0.5]];
    pane(b, key, front.map(|[u, y]| (place(6.99, u, y), [y / pitch, u / pitch])), tone, place(0., 0., floor));
}

/// The bent middle line of the hall. Places are given along it and across it,
/// and the pieces meet in the line that halves each bend.
struct Axis<'a> {
    b: &'a Batch,
    parts: Vec<Section<'a>>,
    starts: Vec<f64>,
    /// Directions across, one for each node.
    across: Vec<[f64; 2]>,
}
impl<'a> Axis<'a> {
    fn new(b: &'a Batch, nodes: &[[f64; 3]]) -> Self {
        let parts: Vec<_> = nodes.windows(2).map(|p| section(b, [p[0][0], p[0][1]], [p[1][0], p[1][1]])).collect();
        let mut starts: Vec<f64> = vec![0.];
        for part in &parts {
            starts.push(starts.last().unwrap() + part.len);
        }
        let normals: Vec<_> = parts.iter().map(|p| [p.dz / p.len, -p.dx / p.len]).collect();
        let across = (0..nodes.len())
            .map(|i| {
                let [p, q] = [normals[i.max(1) - 1], normals[i.min(normals.len() - 1)]];
                let k = 1. + p[0] * q[0] + p[1] * q[1];
                [(p[0] + q[0]) / k, (p[1] + q[1]) / k]
            })
            .collect();
        Self { b, parts, starts, across }
    }
    fn end(&self) -> f64 {
        self.starts[self.parts.len()]
    }
    /// The piece at a distance, and the distance along it.
    fn piece(&self, s: f64) -> (usize, f64) {
        let i = (1..self.parts.len()).rev().find(|&i| s >= self.starts[i]).unwrap_or(0);
        (i, s - self.starts[i])
    }
    fn at(&self, s: f64, u: f64, y: f64) -> Vector3 {
        let (i, t) = self.piece(s);
        let part = &self.parts[i];
        let k = js::max(0., js::min(1., t / part.len));
        let [x, z] = [0, 1].map(|n| self.across[i][n] * (1. - k) + self.across[i + 1][n] * k);
        v3(part.x + t * part.dx / part.len + u * x, y, part.z + t * part.dz / part.len + u * z)
    }
    /// Along and across, of a point of the plan.
    fn of(&self, p: Vector3) -> [f64; 2] {
        let mut best = (f64::INFINITY, [0.; 2]);
        for (part, start) in self.parts.iter().zip(&self.starts) {
            let (x, z) = (p.x - part.x, p.z - part.z);
            let t = (x * part.dx + z * part.dz) / part.len;
            let off = js::max(0., js::max(-t, t - part.len));
            if off < best.0 - 1e-9 {
                best = (off, [start + t, (x * part.dz - z * part.dx) / part.len]);
            }
        }
        best.1
    }
    /// Distances from `a` to `z`, with the nodes between them.
    fn cuts(&self, a: f64, z: f64) -> Vec<f64> {
        let inner = self.starts[1..self.parts.len()].iter().copied().filter(|&s| s > a + 0.01 && s < z - 0.01);
        [a].into_iter().chain(inner).chain([z]).collect()
    }
    /// A strip between two lines along the hall, each an offset and a height.
    /// The pattern keeps its size, and runs on from one piece to the next.
    fn sheet(&self, key: Mat, [a, z]: [f64; 2], [p, q]: [[f64; 2]; 2], tone: Color, tile: f64) {
        let n = if js::abs(p[0] - q[0]) < 0.01 { 1 } else { 0 };
        for pair in self.cuts(a, z).windows(2) {
            let corner = |s: f64, e: [f64; 2]| (self.at(s, e[0], e[1]), [e[n] / tile, s / tile]);
            let (u, v) = (pair[0], pair[1]);
            pane(self.b, key, [corner(u, p), corner(u, q), corner(v, q), corner(v, p)], tone, self.at((u + v) / 2., 0., HALL_FLOOR + 1.2));
        }
    }
    /// A tiled wall across the hall that faces `toward`.
    fn cross(&self, s: f64, toward: f64, tone: Color) {
        let (key, pitch) = (Wall::Square.material(), Wall::Square.pitch());
        let at = |u: f64, y: f64| (self.at(s, u, y), [y / pitch, u / pitch]);
        let top = HALL_FLOOR + ROOM;
        pane(self.b, key, [at(-WALL, FLOOR), at(WALL, FLOOR), at(WALL, top), at(-WALL, top)], tone, self.at(toward, 0., HALL_FLOOR + 1.));
    }
}

/// Floor, tiles, ceiling, lamps and tactile path of the hall. `nodes` are those
/// of its middle line, `stairs` hold three points for each opening: the landing,
/// the end of the opening and the foot of the steps. `way` is the first piece of
/// the walkway.
pub fn hall_finish(b: &Batch, nodes: &[[f64; 3]], stairs: &[[Vector3; 3]], way: [[f64; 2]; 2]) {
    let axis = Axis::new(b, nodes);
    // The closed part of the hall ends 4 m before the first bend, and the end
    // wall stands a little beyond the last node.
    let (a, z) = (axis.starts[1] - 3.98, axis.end() + 0.19);
    let top = HALL_FLOOR + ROOM;
    let door = DOOR.map(|t| axis.starts[axis.parts.len() - 1] + t);
    // White boards, open over the steps only.
    let mut holes: Vec<[f64; 4]> = stairs
        .iter()
        .map(|p| {
            let [[s, u], [t, v]] = [p[0], p[1]].map(|p| axis.of(p));
            let x = (u + v) / 2.;
            [js::min(s, t), js::max(s, t), x - STAIR_HALF, x + STAIR_HALF]
        })
        .collect();
    js::sort_by(&mut holes, |p, q| p[2] - q[2]);
    let mut cuts: Vec<f64> = holes.iter().flat_map(|h| [h[0], h[1]]).filter(|&s| s > a && s < z).chain([a, z]).collect();
    js::sort_by(&mut cuts, |p, q| p - q);
    let board = tint(0xf0efe8, 2.4);
    for pair in cuts.windows(2).filter(|p| p[1] - p[0] > 0.001) {
        let middle = (pair[0] + pair[1]) / 2.;
        let mut from = -WALL;
        for [_, _, l, r] in holes.iter().filter(|h| middle > h[0] && middle < h[1]) {
            axis.sheet(CEILING, [pair[0], pair[1]], [[from, top], [*l, top]], board, CEILING_PITCH);
            from = *r;
        }
        axis.sheet(CEILING, [pair[0], pair[1]], [[from, top], [WALL, top]], board, CEILING_PITCH);
    }
    for s in js::upto(a + 1.4, z - 1., 3.) {
        let (i, t) = axis.piece(s);
        for u in [-2.2, 2.2] {
            axis.parts[i].at(Mat::STEEL, u, top - 0.012, 0.28, 0.024, 0xb9bdbe, 1.3, t);
            axis.parts[i].at(Mat::LAMP, u, top - 0.034, 0.16, 0.022, 0xf4f6ee, 1.2, t);
        }
    }
    // Grey granite in slabs of 0.6 m, every eighth course dark.
    axis.sheet(GLOSS_PAVING, [a, z], [[-WALL, FLOOR], [WALL, FLOOR]], tint(0xb7b5af, 1.05), 2.4);
    for k in js::upto(js::ceil(a / 4.8), z / 4.8 - 0.2, 1.) {
        axis.sheet(GLOSS_PAVING, [k * 4.8, k * 4.8 + 0.6], [[-WALL, FLOOR + 0.003], [WALL, FLOOR + 0.003]], color(0x7b7973), 2.4);
    }
    // Beige tiles with upright brown stripes.
    let (key, pitch, tone) = (Wall::Square.material(), Wall::Square.pitch(), tint(BEIGE, 1.35));
    for s in SIDES {
        let mut runs = vec![[a, z]];
        if s > 0. {
            runs = vec![[a, door[0]], [door[1], z]];
            axis.sheet(key, door, [[WALL, HEAD], [WALL, top]], tone, pitch);
        }
        for run in runs {
            axis.sheet(key, run, [[s * WALL, FLOOR], [s * WALL, top]], tone, pitch);
            let x = s * (WALL - 0.006);
            for d in js::upto(js::ceil(run[0] / 3.6) * 3.6, run[1] - 0.6, 3.6) {
                axis.sheet(key, [d, d + 0.4], [[x, FLOOR], [x, top]], tint(BROWN, 1.35), pitch);
            }
            let x = s * (WALL - 0.012);
            axis.sheet(Mat::BASE, run, [[x, FLOOR], [x, FLOOR + 0.13]], color(0x2b2a29), 1.);
        }
    }
    axis.cross(a, a + 2., tone);
    axis.cross(z, z - 2., tone);
    // Steel frame of the doors to the walkway (30441).
    let last = axis.parts.last().unwrap();
    let (mid, wide) = ((DOOR[0] + DOOR[1]) / 2., DOOR[1] - DOOR[0]);
    last.at(Mat::STEEL, 7.84, HEAD - 0.035, 0.3, 0.07, METAL, wide, mid);
    for t in [DOOR[0] + 0.03, DOOR[1] - 0.03] {
        last.at(Mat::STEEL, 7.84, (HALL_FLOOR + HEAD) / 2., 0.3, HEAD - HALL_FLOOR, METAL, 0.06, t);
    }
    // Tactile path from the foot of the steps down the middle to the doors.
    let level = FLOOR + 0.012;
    let on = |s: f64, u: f64| axis.at(s, u, level);
    let way = section(b, way[0], way[1]);
    let turn = way.point(0., level, 0.56);
    let end = axis.of(turn)[0];
    let feet: Vec<_> = stairs.iter().map(|p| axis.of(p[2])).filter(|p| p[0] > a + 0.5 && p[0] < end - 3.).collect();
    for &[s, u] in &feet {
        guide(b, Mat::BUMPS, on(s, u - 1.), on(s, u + 1.), 0.3);
        guide(b, Mat::RIBS, on(s + 0.15, u), on(s + 1.35, u), 0.3);
        guide(b, Mat::RIBS, on(s + 1.2, u - js::sign(u) * 0.15), on(s + 1.2, js::sign(u) * 0.15), 0.3);
    }
    let start = feet.iter().map(|p| p[0] + 1.05).fold(f64::INFINITY, js::min);
    if start < end {
        for pair in axis.cuts(start, end - 0.3).windows(2) {
            guide(b, Mat::RIBS, on(pair[0], 0.), on(pair[1], 0.), 0.3);
        }
    }
    guide(b, Mat::BUMPS, on(end - 0.3, 0.), on(end + 0.3, 0.), 0.6);
    guide(b, Mat::RIBS, way.point(0., level, 0.86), way.point(0., level, start_of_way(0.) - 0.3), 0.3);
}

/// The gates to the exits on both sides of the way to the other line, with the
/// sign over them (23365, 32684). Nobody goes out here, so their arms are shut.
/// Number and pitch fill the width that the stairs leave.
pub fn way_out(part: &Section, t: f64, sign: Mat) {
    const PITCH: f64 = 0.9;
    let up = |h: f64| HALL_FLOOR + h;
    for s in SIDES {
        for k in js::range(0., 7.) {
            let u = s * (2.21 + k * PITCH);
            part.at(Mat::STEEL, u, up(0.5), 0.26, 1., 0xb4b8b9, 1.3, t);
            part.at(Mat::RUBBER, u, up(1.015), 0.27, 0.03, 0x24282a, 1.32, t);
            for e in SIDES {
                let tone = if e * s > 0. { 0x3fae66 } else { 0xc64336 };
                part.at(Mat::LIGHT, u, up(0.86), 0.12, 0.12, tone, 0.014, t + e * 0.655);
            }
            if k < 6. {
                // A level arm across the lane and one that hangs down.
                let [hub, tip, low] = [(0.13, 0.86), (0.7, 0.86), (0.44, 0.42)].map(|(o, h)| part.point(u + s * o, up(h), t));
                for end in [tip, low] {
                    part.rod(Mat::PAINT, hub, end, 0.022, 0xc8472f);
                }
            }
        }
        part.at(sign, s * 4.85, up(1.95), 2.39, 0.6, 0xffffff, 0.12, t);
        for o in [-0.9, 0.9] {
            part.at(Mat::STEEL, s * 4.85 + o, up(ROOM - 0.02), 0.04, 0.08, METAL, 0.04, t);
        }
    }
}

/// Where the walkway leaves the outer face of the hall wall, which it meets at
/// an angle.
pub fn start_of_way(u: f64) -> f64 {
    8.62 - 0.0748 * u
}
/// Lining of the walkway: small grey tiles, milky shoulders, a dark deck behind
/// a green truss, tubes and an orange handrail (23368, 30442). `mitre` is the
/// tangent of half the turn, the inner side lies at negative offsets.
pub fn walkway_finish(b: &Batch, route: &[[f64; 2]; 3], mitre: f64) {
    const LEVEL: f64 = 23.772;
    let parts = [section(b, route[0], route[1]), section(b, route[1], route[2])];
    let ends = |j: usize, u: f64| {
        let cut = js::max(0., -u) * mitre;
        if j == 0 { [start_of_way(u), parts[0].len - cut] } else { [cut, parts[1].len] }
    };
    // Angles of the outer normals of both pieces.
    let turn = [0, 1].map(|j| js::atan2(-parts[j].dx, parts[j].dz));
    let round = |k: f64, r: f64, y: f64| {
        let angle = turn[0] + (turn[1] - turn[0]) * k / 6.;
        v3(route[1][0] + r * js::cos(angle), y, route[1][1] + r * js::sin(angle))
    };
    // A strip between two lines along both pieces, and round the outside of the bend.
    let lay = |key: Mat, [p, q]: [[f64; 2]; 2], back: f64, tone: Color, tile: f64| {
        for (j, part) in parts.iter().enumerate() {
            let corner = |[u, y]: [f64; 2], k: usize| {
                let t = ends(j, u)[k] - if j == 0 && k == 0 { back } else { 0. };
                (part.point(u, y, t), [u / tile, t / tile])
            };
            pane(b, key, [corner(p, 0), corner(q, 0), corner(q, 1), corner(p, 1)], tone, part.point(0., 25., part.len / 2.));
        }
        if p[0] < 0. || q[0] < 0. {
            return;
        }
        let long = js::abs(turn[1] - turn[0]) * js::max(p[0], q[0]) / 6.;
        for k in js::range(0., 6.) {
            let corner = |[r, y]: [f64; 2], k: f64| (round(k, r, y), [r / tile, k * long / tile]);
            pane(b, key, [corner(p, k), corner(q, k), corner(q, k + 1.), corner(p, k + 1.)], tone, round(k + 0.5, 1.7, 25.));
        }
    };
    // The floor starts under the doors of the hall.
    for u in SIDES {
        lay(Wall::Mosaic.material(), [[0., LEVEL], [u * 3.45, LEVEL]], 0.29, tint(0xb4b5b1, 1.05), Wall::Mosaic.pitch());
    }
    let sill = |u: f64, o: f64| (parts[0].point(u, LEVEL + 0.004, start_of_way(u) - o), [0.; 2]);
    pane(b, Mat::STEEL, [sill(-3.45, 0.34), sill(3.45, 0.34), sill(3.45, 0.22), sill(-3.45, 0.22)], color(METAL), parts[0].point(0., 25., 8.));
    let (milk, deck) = (tint(0xbfe8dc, 1.7), tint(0x59665f, 1.4));
    for u in SIDES {
        lay(ROOF_DECK, [[0., 26.28], [u * 2.64, 26.28]], 0., deck, 0.8);
        lay(Mat::PAINT, [[u * 2.64, 26.28], [u * 3.19, 25.92]], 0., milk, 1.);
        lay(Mat::PAINT, [[u * 3.19, 25.92], [u * 3.42, 25.28]], 0., milk, 1.);
    }
    for (j, part) in parts.iter().enumerate() {
        let on = |u: f64, y: f64, t: f64| part.point(u, y, t);
        let bays = js::ceil(part.len / 2.3);
        let [from, to] = ends(j, -2.6);
        let beams: Vec<f64> = js::range_to(0., bays).map(|i| i * part.len / bays).filter(|&t| t > from + 0.1 && t < to - 0.1).collect();
        for &t in &beams {
            part.at(Mat::PAINT, 0., 26.17, 5.2, 0.1, GREEN, 0.08, t);
        }
        for u in [-1.3, 1.3] {
            let [p, q] = ends(j, u);
            b.rod(Mat::PAINT, on(u, 26.07, p), on(u, 26.07, q), 0.035, GREEN, 0.07);
        }
        for (i, pair) in beams.windows(2).enumerate() {
            let u = if i % 2 == 0 { 1.3 } else { -1.3 };
            b.rod(Mat::PAINT, on(-u, 26.07, pair[0]), on(u, 26.07, pair[1]), 0.02, GREEN, 0.);
            if i % 2 == 0 {
                part.at(Mat::LAMP, 0., 26.02, 0.16, 0.03, 0xf4f6ee, 1.2, (pair[0] + pair[1]) / 2.);
            }
        }
        for s in SIDES {
            let u = s * 3.36;
            let [p, q] = ends(j, u);
            // Past the open leaf of the door.
            let p = if j == 0 { p + 1.2 } else { p };
            b.rod(Mat::PAINT, on(u, 24.66, p), on(u, 24.66, q), 0.045, ORANGE, 0.);
            for t in js::upto(p + 0.3, q, 2.3) {
                part.at(Mat::STEEL, s * 3.41, 24.63, 0.1, 0.03, METAL, 0.03, t);
            }
        }
    }
    for k in js::range(0., 6.) {
        b.rod(Mat::PAINT, round(k, 3.36, 24.66), round(k + 1., 3.36, 24.66), 0.045, ORANGE, 0.);
    }
    // The glass doors stand open against the sides (30441).
    for u in [-3.3, 3.3] {
        let t = start_of_way(u) + 0.6;
        parts[0].at(Mat::GLASS, u, 24.83, 0.024, 1.96, 0x9ab4bd, 0.94, t);
        for y in [23.83, 25.8] {
            parts[0].at(Mat::STEEL, u, y, 0.045, 0.06, METAL, 1., t);
        }
        for o in [-0.48, 0.48] {
            parts[0].at(Mat::STEEL, u, 24.815, 0.045, 1.97, METAL, 0.04, t + o);
        }
    }
    let y = LEVEL + 0.012;
    let (first, last) = (&parts[0], &parts[1]);
    guide(b, Mat::RIBS, first.point(0., y, start_of_way(0.) - 0.2), first.point(0., y, first.len - 0.3), 0.3);
    guide(b, Mat::BUMPS, first.point(0., y, first.len - 0.3), first.point(0., y, first.len + 0.3), 0.6);
    guide(b, Mat::RIBS, last.point(0., y, 0.3), last.point(0., y, last.len - 0.6), 0.3);
    guide(b, Mat::BUMPS, last.point(-0.45, y, last.len - 0.45), last.point(0.45, y, last.len - 0.45), 0.3);
}
