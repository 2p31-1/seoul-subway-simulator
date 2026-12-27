//! Concrete, asphalt, soil and grass laid on the terrain of a tile.
use super::apron::Raised;
use super::data::{Cover, Plot, Thing};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Program, Surfaces, WEB_LOOK, mat};
use crate::model::{Draw, Instance};
use crate::scene::campus::Floor;
use crate::scene::geometry::Batch;
use crate::scene::land::{Land, Surface};
use crate::scene::stair_pit::outline;
use crate::scene::street_finish::{ASPHALT, MARKING, PAINTED, SIDEWALK, street_materials};
use crate::scene::subway_entrances::{entrance_apron, entrances_near, opens};
use std::sync::Arc;

pub(super) type Point = [f64; 2];
const GROUND: Mat = mat("Town ground");
const COVER: Mat = mat("Town cover");
const PAVERS: Mat = mat("Town pavers");
const LAWN: Mat = mat("Town lawn");
const LINES: Mat = mat("Town lines");
/// Copies of the street surfaces. They follow the rain with the streets.
pub const SURFACES: [Mat; 3] = [GROUND, COVER, LINES];
/// The terrain is made of right triangles with sides of 32 m.
const GRID: f64 = 32.;
/// Squares that rise to a pavement are cut finer.
const FINE: f64 = 4.;

/// Five centimetres are too little to tell two surfaces apart from 200 m on,
/// so each layer is also drawn a little nearer than the one below.
/// The street surface multiplies its colour by 0.084, the reflectance of
/// asphalt. Undoing that here leaves its grain, stains and rain, and lets the
/// tones below state the reflectance itself.
fn surfaces(kit: &Surfaces) {
    struct Ready;
    street_materials(kit);
    kit.memo.get(|| {
        let bare = rgb(1. / 0.084, 1. / 0.082, 1. / 0.082);
        let layers =
            [("Town ground", ASPHALT, 1., bare), ("Town cover", ASPHALT, 2., bare), ("Town lines", PAINTED, 3., Color::default())];
        for (name, from, layer, color) in layers {
            // The yards and covers carry their tones in the vertices.
            let vertex_colors = from == ASPHALT;
            kit.set(name, Material { color, vertex_colors, polygon_offset: Some([-layer, -4. * layer]), ..(*kit.material(from)).clone() });
        }
        // Grass has blades instead of the cracks of the asphalt, and follows the season.
        if !WEB_LOOK {
            let lawn = Material { vertex_colors: true, roughness: 1., polygon_offset: Some([-2., -8.]), ..Material::standard() };
            kit.set("Town lawn", lawn.with_program(Program("seoul-lawn"), vec![("season", vec![0.; 4].into())]));
        }
        // The blocks of the sidewalks, one sheet to 3.2 m.
        kit.set("Town pavers", Material { vertex_colors: true, polygon_offset: Some([-2., -8.]), ..(*kit.material(SIDEWALK)).clone() });
        Ready
    });
}

/// Cut a convex polygon where the plane `axis(p) = k` crosses it.
pub fn halve(polygon: &[Point], axis: fn(Point) -> f64, k: f64) -> [Vec<Point>; 2] {
    part(polygon, &|p| axis(p) - k)
}
/// The parts of a convex polygon where `side`, linear in the place, is negative and positive.
fn part(polygon: &[Point], side: &dyn Fn(Point) -> f64) -> [Vec<Point>; 2] {
    let (mut low, mut high) = (Vec::with_capacity(polygon.len() + 1), Vec::with_capacity(polygon.len() + 1));
    let mut a = *polygon.last().unwrap();
    for &b in polygon {
        let (s, t) = (side(a), side(b));
        if s * t < 0. {
            let f = s / (s - t);
            let p = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
            low.push(p);
            high.push(p);
        }
        if t <= 0. {
            low.push(b);
        }
        if t >= 0. {
            high.push(b);
        }
        a = b;
    }
    [low, high]
}
fn twice_area(polygon: &[Point]) -> f64 {
    (0..polygon.len()).map(|i| (polygon[i], polygon[(i + 1) % polygon.len()])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum()
}
/// 볼록한 조각에서 볼록한 네모를 뺀 나머지. 닿지 않으면 그대로다.
fn without(polygon: Vec<Point>, quad: &[Point; 4]) -> Vec<Vec<Point>> {
    let apart = |k: usize| {
        let range = |l: &[Point]| [js::min_of(l.iter().map(|p| p[k])), js::max_of(l.iter().map(|p| p[k]))];
        let ([a, b], [c, d]) = (range(&polygon), range(quad));
        a >= d || b <= c
    };
    if apart(0) || apart(1) {
        return vec![polygon];
    }
    let turn = twice_area(quad).signum();
    let (mut inside, mut out) = (polygon.clone(), vec![]);
    for i in 0..4 {
        let (a, b) = (quad[i], quad[(i + 1) % 4]);
        let [beyond, rest] = part(&inside, &|p| ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) * turn);
        if rest.len() < 3 {
            return vec![polygon];
        }
        if beyond.len() > 2 {
            out.push(beyond);
        }
        inside = rest;
    }
    if twice_area(&inside).abs() < 1e-3 { vec![polygon] } else { out }
}
/// 출구가 땅에 낸 구멍과 그 앞바닥. 마당의 윤곽은 자료를 만들 때 있던 출구만 비켜 가므로, 나중에 더한 출구에서는
/// 마당이 계단을 메우고 앞바닥 위로 비쳤다(부평 6, 신당 12, 왕십리 6).
struct Exits {
    pits: Vec<[Point; 4]>,
    aprons: Vec<[Point; 4]>,
}
impl Exits {
    fn near(b: &Batch, plot: &Plot, land: &dyn Land) -> Self {
        let mut out = Self { pits: vec![], aprons: vec![] };
        let Some(ring) = plot.covers.first().and_then(|c| c.2.first()).filter(|r| !r.is_empty() && !WEB_LOOK) else { return out };
        let [x, z] = [0, 1].map(|k| ring.iter().map(|p| p[k]).sum::<f64>() / ring.len() as f64);
        for e in entrances_near(x, z).filter(|e| opens(land, &b.course.line.code, e)) {
            let (s, c) = js::sin_cos(e.yaw);
            let at = |[u, v]: Point| [e.x + c * u + s * v, e.z - s * u + c * v];
            if let Some(far) = land.dug_to(e) {
                // 구멍의 가장자리에 놓인 꼭짓점을 구멍 안으로 보지 않게 조금 넓힌다.
                const RIM: f64 = 0.03;
                let q = outline(e, far);
                out.pits.push([0, 1, 2, 3].map(|i| {
                    let (u, v) = ([-1., 1., 1., -1.][i] * RIM, [-1., -1., 1., 1.][i] * RIM);
                    [q[i][0] + c * u + s * v, q[i][1] - s * u + c * v]
                }));
            }
            // 앞바닥은 마당 위에 조금 걸친다.
            const LAP: f64 = 0.1;
            let [left, right, ahead, rear] = entrance_apron(land, e).map(|d| js::max(0., d - LAP));
            let (w, l) = (e.width / 2., e.length / 2.);
            out.aprons.push([[-w - left, -l - ahead], [w + right, -l - ahead], [w + right, l + rear], [-w - left, l + rear]].map(at));
        }
        out
    }
    /// 광장은 스스로 포장된 바닥이라 구멍만 뺀다.
    fn clear(&self, polygon: Vec<Point>, cover: Cover) -> Vec<Vec<Point>> {
        let aprons = if cover == Cover::Plaza { &[][..] } else { &self.aprons[..] };
        self.pits.iter().chain(aprons).fold(vec![polygon], |parts, quad| parts.into_iter().flat_map(|p| without(p, quad)).collect())
    }
}
/// The parts of a triangle that each lie on one triangle of the terrain.
fn facets(triangle: [Point; 3], out: &mut Vec<Vec<Point>>) {
    let mut pieces = vec![triangle.to_vec()];
    for axis in [|p: Point| p[0], |p: Point| p[1], |p: Point| p[0] + p[1]] {
        let along = triangle.map(axis);
        let (low, high) = (js::min_of(along), js::max_of(along));
        let mut k = ((low / GRID).floor() + 1.) * GRID;
        while k < high {
            pieces = pieces.iter().flat_map(|p| halve(p, axis, k)).filter(|p| p.len() > 2).collect();
            k += GRID;
        }
    }
    out.append(&mut pieces);
}
/// Cut a convex polygon along a grid.
fn chop(polygon: Vec<Point>, step: f64) -> Vec<Vec<Point>> {
    let mut pieces = vec![polygon];
    for axis in [|p: Point| p[0], |p: Point| p[1]] {
        pieces = pieces
            .into_iter()
            .flat_map(|polygon| {
                let along = || polygon.iter().map(|p| axis(*p));
                let (low, high) = (js::min_of(along()), js::max_of(along()));
                let mut out = vec![polygon];
                let mut k = ((low / step).floor() + 1.) * step;
                while k < high {
                    let [near, far] = halve(&out.pop().unwrap(), axis, k);
                    out.extend([near, far].into_iter().filter(|p| p.len() > 2));
                    k += step;
                }
                out
            })
            .collect();
    }
    pieces
}
/// The faces of a polygon with holes, cut along the terrain.
pub fn split(rings: &[Vec<Point>]) -> Vec<Vec<Point>> {
    let mut rings: Vec<Vec<Vector2>> = rings.iter().map(|r| r.iter().map(|p| Vector2::new(p[0], p[1])).collect()).collect();
    let Some((outer, holes)) = rings.split_first_mut() else { return vec![] };
    let faces = triangulate_shape(outer, holes);
    let points: Vec<Point> = rings.iter().flatten().map(|p| [p.x, p.y]).collect();
    let mut out = vec![];
    for face in faces {
        facets(face.map(|i| points[i]), &mut out);
    }
    out
}

impl Cover {
    /// Top above the terrain. The second layer lies on the yards, below the
    /// carriageways at 19 cm.
    pub fn rise(self) -> f64 {
        match self {
            Cover::Floor => 0.05,
            Cover::Plaza => 0.12,
            _ => 0.1,
        }
    }
}
/// Whether a point lies inside the outer ring and in none of the holes.
pub fn within(rings: &[Vec<Point>], [x, z]: Point) -> bool {
    let inside = |ring: &Vec<Point>| {
        let edges = (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()]));
        edges.filter(|([a, b], [u, v])| (*b > z) != (*v > z) && x < a + (u - a) * (z - b) / (v - b)).count() % 2 == 1
    };
    rings.split_first().is_some_and(|(outer, holes)| inside(outer) && !holes.iter().any(inside))
}
/// Nothing covers the mouth of a tunnel or an open cutting.
pub fn masked(floor: Floor, x: f64, z: f64, ground: f64) -> bool {
    floor(x, z, 1., 1., 0.) > ground - 0.25
}

/// 이 높이까지는 지붕이 땅 위로 나와도 레일은 땅보다 낮다. 땅 위의 선로와 고가에서는 더 높다.
const SUNK: f64 = 4.2;
/// 선로를 비킬 때 조각을 이만큼까지 잘게 나눈다.
const CHIP: f64 = 1.5;
/// 가로 `w`, 세로 `l`인 자리가 파인 선로의 열차 자리나 땅의 구멍에 걸리는가.
pub(super) fn sunken(land: &dyn Land, floor: Floor, [x, z]: Point, [w, l]: [f64; 2]) -> bool {
    let over = floor(x, z, w, l, 0.) - land.ground(x, z);
    over > -0.25 && over < SUNK || land.hollow(x, z)
}
/// 파인 선로에 걸치는 조각에서 선로 위를 뺀 나머지. 걸치지 않으면 그대로다. 땅의 얕은 데서는
/// 32 m짜리 조각의 가운데가 선로를 비켜도 가장자리가 열차 자리를 덮는다.
fn beside(polygon: &[Point], land: &dyn Land, floor: Floor) -> Vec<Vec<Point>> {
    let (mut todo, mut kept, mut cut) = (vec![polygon.to_vec()], vec![], false);
    while let Some(part) = todo.pop() {
        let [x, z] = [0, 1].map(|k| [js::min_of(part.iter().map(|p| p[k])), js::max_of(part.iter().map(|p| p[k]))]);
        let (w, l) = (x[1] - x[0], z[1] - z[0]);
        let middle = [(x[0] + x[1]) / 2., (z[0] + z[1]) / 2.];
        let low = js::min_of(part.iter().map(|p| land.ground(p[0], p[1])));
        let hole = part.iter().chain([&middle]).any(|p| land.hollow(p[0], p[1]));
        if floor(middle[0], middle[1], w, l, 0.) <= low - 0.25 && !hole {
            kept.push(part);
        } else if js::max(w, l) > CHIP {
            let halves = if w > l { halve(&part, |p| p[0], middle[0]) } else { halve(&part, |p| p[1], middle[1]) };
            todo.extend(halves.into_iter().filter(|p| p.len() > 2));
        } else if hole || sunken(land, floor, middle, [w, l]) {
            cut = true;
        } else {
            kept.push(part);
        }
    }
    if cut { kept } else { vec![polygon.to_vec()] }
}

/// Everything of one layer of a tile.
struct Sheet {
    geometry: Geometry,
    material: Mat,
    rise: f64,
}
impl Sheet {
    fn new(material: Mat, rise: f64) -> Self {
        Self { geometry: Geometry { has: Has { normal: true, uv: true, color: true }, ..Geometry::default() }, material, rise }
    }
    /// A convex polygon of one tone, without what lies over a sunken track.
    fn lay(&mut self, polygon: &[Point], land: &dyn Land, floor: Floor, tone: [f64; 3]) {
        let [x, z] = [0, 1].map(|k| polygon.iter().map(|p| p[k]).sum::<f64>() / polygon.len() as f64);
        if masked(floor, x, z, land.ground(x, z)) {
            return;
        }
        for part in beside(polygon, land, floor) {
            self.face(&part, land, tone);
        }
    }
    fn face(&mut self, polygon: &[Point], land: &dyn Land, tone: [f64; 3]) {
        let g = &mut self.geometry;
        let first = g.vertices.len() as u32;
        let area: f64 = (0..polygon.len()).map(|i| {
            let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
            a[0] * b[1] - b[0] * a[1]
        }).sum();
        if area.abs() < 0.02 {
            return;
        }
        let [x, z] = [0, 1].map(|k| polygon.iter().map(|p| p[k]).sum::<f64>() / polygon.len() as f64);
        for p in polygon {
            // Negative U selects paving in map metres. The blocks repeat every
            // 3.2 m and count from the tile, to keep their joints sharp.
            let near = |v: f64, middle: f64| v / 3.2 - (middle / 1408.).floor() * 440.;
            let uv = if self.material == PAVERS { [near(p[0], x), near(p[1], z)] } else { [-1., 0.] };
            g.vertices.push(Vertex::at([p[0], land.ground(p[0], p[1]) + self.rise, p[1]], uv).with_color(tone));
        }
        for i in 1..polygon.len() as u32 - 1 {
            // Seen from above, a positive area runs clockwise.
            let (b, c) = if area > 0. { (first + i + 1, first + i) } else { (first + i, first + i + 1) };
            g.indices.extend([first, b, c]);
        }
    }
    /// The side of a raised square, down to the land, seen from both sides.
    fn side(&mut self, ring: &[Point], raised: &Raised, floor: Floor) {
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let length = js::hypot(&[b[0] - a[0], b[1] - a[1]]);
            let count = (length / 2.).ceil().max(1.);
            let at = |k: f64| {
                let (x, z) = (a[0] + (b[0] - a[0]) * k / count, a[1] + (b[1] - a[1]) * k / count);
                (x, z, raised.ground(x, z), raised.land.ground(x, z))
            };
            for k in 0..count as usize {
                let (p, q) = (at(k as f64), at(k as f64 + 1.));
                if js::max(p.2 - p.3, q.2 - q.3) < 0.03 || floor(p.0, p.1, 1., 1., 0.) > p.3 - 0.25 || raised.hollow(p.0, p.1) {
                    continue;
                }
                let g = &mut self.geometry;
                let long = length / count / 3.2;
                let corners = [(p, p.2 + self.rise, 0.), (q, q.2 + self.rise, long), (q, q.3 - 0.1, long), (p, p.3 - 0.1, 0.)];
                for order in [[0, 1, 2, 3], [3, 2, 1, 0]] {
                    let first = g.vertices.len() as u32;
                    for (p, y, u) in order.map(|i| corners[i]) {
                        g.vertices.push(Vertex::at([p.0, y, p.1], [u, y / 3.2]).with_color([0.6; 3]));
                    }
                    g.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
                }
            }
        }
    }
    fn finish(self, b: &Batch) {
        if self.geometry.indices.is_empty() {
            return;
        }
        let shape = Arc::new(self.geometry.compute_vertex_normals().bound());
        let mut draw = Draw::instanced(&shape, self.material, vec![Instance::new(&Matrix4::new(), [1.; 3])]);
        draw.receive_shadow = true;
        b.push(draw);
    }
}
/// The share of red, green and blue light a surface returns. The values are
/// estimates for weathered surfaces under the light of this map, set beside the
/// terrain (0.19) and the carriageways (0.084). Yards differ from house to
/// house: old and new concrete, blocks, tiles, asphalt and green floor paint.
fn tone(cover: Cover, tone: u8) -> [f64; 3] {
    const YARDS: [[f64; 3]; 8] = [
        [0.195, 0.189, 0.175],
        [0.168, 0.162, 0.15],
        [0.232, 0.225, 0.207],
        [0.148, 0.146, 0.141],
        [0.205, 0.183, 0.153],
        [0.192, 0.143, 0.118],
        [0.118, 0.117, 0.115],
        [0.142, 0.156, 0.14],
    ];
    let (base, spread) = match cover {
        Cover::Floor => return YARDS[tone as usize],
        Cover::Alley => ([0.1, 0.099, 0.097], 0.1),
        Cover::Parking => ([0.1, 0.099, 0.098], 0.12),
        Cover::Soil => ([0.208, 0.158, 0.106], 0.2),
        Cover::Lawn => ([0.084, 0.1, 0.043], 0.2),
        Cover::Beds => ([0.132, 0.1, 0.066], 0.16),
        Cover::Pitch => ([0.35, 0.275, 0.19], 0.08),
        // Shades of the block texture, not a reflectance.
        // Granite of a square is greyer than new pavement blocks.
        Cover::Plaza => ([0.68, 0.66, 0.63], 0.1),
    };
    base.map(|v| v * (1. + spread * (tone as f64 / 3.5 - 1.)))
}
/// Granite along the edge of a square, except on the edges of the tile.
fn kerb(b: &Batch, ring: &[Point], land: &dyn Land, floor: Floor) {
    const TILE: f64 = 176.;
    for i in 0..ring.len() {
        let ([x, z], [u, v]) = (ring[i], ring[(i + 1) % ring.len()]);
        let cut = |a: f64, b: f64| js::abs(a - b) < 0.12 && js::abs(a / TILE - js::round(a / TILE)) * TILE < 0.12;
        let length = js::hypot(&[u - x, v - z]);
        let (mx, mz) = ((x + u) / 2., (z + v) / 2.);
        if length < 0.6 || cut(x, u) || cut(z, v) || b.on_street(mx, mz, 0.1) || masked(floor, mx, mz, land.ground(mx, mz)) {
            continue;
        }
        let count = (length / 8.).ceil();
        for k in 0..count as usize {
            let at = |t: f64| {
                let (px, pz) = (x + (u - x) * t, z + (v - z) * t);
                v3(px, land.ground(px, pz) + 0.07, pz)
            };
            let middle = at((k as f64 + 0.5) / count);
            if sunken(land, floor, [middle.x, middle.z], [length / count; 2]) {
                continue;
            }
            b.rod(Mat::CEMENT, at(k as f64 / count), at((k as f64 + 1.) / count), 0.1, 0xb9b6ae, 0.2);
        }
    }
}
/// Whether a bay of waiting taxis lies in this ring.
pub(super) fn taxi_bay(plot: &Plot, ring: &[Point]) -> bool {
    let inside = |[x, z]: Point| {
        (0..ring.len()).fold(false, |odd, i| {
            let ([a, b], [c, d]) = (ring[i], ring[(i + 1) % ring.len()]);
            odd ^ ((b > z) != (d > z) && x < (c - a) * (z - b) / (d - b) + a)
        })
    };
    plot.things.iter().any(|t| t.1 == Thing::Taxi && inside([t.0[0], t.0[1]]))
}
pub fn draw(b: &Batch, plot: &Plot, raised: &Raised, floor: Floor) {
    let land = raised.land;
    let exits = Exits::near(b, plot, land);
    surfaces(&b.kit);
    let mut sheets = [(GROUND, Cover::Floor), (COVER, Cover::Alley), (PAVERS, Cover::Plaza), (LAWN, Cover::Lawn)].map(|(m, cover)| Sheet::new(m, cover.rise()));
    for (cover, shade, rings) in &plot.covers {
        let sheet = &mut sheets[match cover {
            Cover::Floor => 0,
            Cover::Plaza => 2,
            Cover::Lawn if !WEB_LOOK => 3,
            _ => 1,
        }];
        let tone = tone(*cover, *shade);
        let lifted = raised.any() && (*cover == Cover::Plaza || *cover == Cover::Parking && taxi_bay(plot, &rings[0]));
        for polygon in split(rings).into_iter().flat_map(|p| exits.clear(p, *cover)) {
            if lifted {
                chop(polygon, FINE).iter().for_each(|p| sheet.lay(p, raised, floor, tone));
            } else {
                sheet.lay(&polygon, land, floor, tone);
            }
        }
        if lifted {
            rings.iter().for_each(|ring| sheet.side(ring, raised, floor));
        }
    }
    sheets.into_iter().for_each(|s| s.finish(b));
    plot.covers.iter().filter(|c| c.0 == Cover::Plaza).for_each(|c| kerb(b, &c.2[0], raised, floor));
    // White lines at the sides and the head of every parking space.
    for &[x, z, angle] in &plot.stalls {
        if sunken(land, floor, [x, z], [5.6; 2]) {
            continue;
        }
        let (c, s) = (js::cos(angle), js::sin(angle));
        let slope = |a: f64, b: f64| (land.ground(x + a, z + b) - land.ground(x - a, z - b)) / 2.;
        let (gx, gz) = (slope(1., 0.), slope(0., 1.));
        for (u, v, w, l) in [(0., -1.25, 5., 0.1), (0., 1.25, 5., 0.1)] {
            let (px, pz) = (x + u * c - v * s, z + u * s + v * c);
            let y = land.ground(px, pz) + 0.115;
            // The line follows the slope of the ground.
            let (ax, az, bx, bz) = (c * w, s * w, -s * l, c * l);
            let mut m = Matrix4::new();
            m.set([ax, 0., bx, px, ax * gx + az * gz, 1., bx * gx + bz * gz, y, az, 0., bz, pz, 0., 0., 0., 1.]);
            b.add(&MARKING, LINES, &m, 0xdcdcd4);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(p: &[Point]) -> f64 {
        (0..p.len()).map(|i| p[i][0] * p[(i + 1) % p.len()][1] - p[(i + 1) % p.len()][0] * p[i][1]).sum::<f64>().abs() / 2.
    }
    /// 32 m 조각의 꼭짓점과 가운데를 비켜난 구멍도 뺀다.
    #[test]
    fn a_yard_leaves_the_stairs_of_an_exit_open() {
        let yard = vec![[0., 0.], [32., 0.], [0., 32.]];
        let inside = |q: &[Point; 4], p: Point| within(&[q.to_vec()], p);
        let hole = |x: f64, z: f64, a: f64| [[-1.5, -4.], [1.5, -4.], [1.5, 4.], [-1.5, 4.]].map(|[u, v]| [x + a.cos() * u + a.sin() * v, z - a.sin() * u + a.cos() * v]);
        for quad in [hole(8., 7., 0.4), hole(16., 16., 0.8), hole(5., 1., 2.)] {
            for quad in [quad, [quad[3], quad[2], quad[1], quad[0]]] {
                let left = without(yard.clone(), &quad);
                for i in 0..64 {
                    for j in 0..64 {
                        let p = [0.27 + i as f64 * 0.5, 0.31 + j as f64 * 0.5];
                        let laid = left.iter().filter(|part| within(&[part.to_vec()], p)).count();
                        assert_eq!(laid, usize::from(within(&[yard.clone()], p) && !inside(&quad, p)), "{p:?}");
                    }
                }
            }
        }
        assert_eq!(without(yard.clone(), &hole(40., 8., 0.)), vec![yard]);
    }
    /// 선로가 땅보다 1.8 m 낮은 자리(4호선 이촌과 동작 사이). 바닥은 열차 자리만 비우고 나머지는 남긴다.
    #[test]
    fn covers_leave_a_sunken_track_open() {
        struct Flat;
        impl Surface for Flat {
            fn ground(&self, _: f64, _: f64) -> f64 {
                10.
            }
        }
        impl Land for Flat {}
        let at = |roof: f64| move |x: f64, _: f64, w: f64, _: f64, _: f64| if (x - 24.).abs() < w / 2. + 3.27 { roof } else { f64::NEG_INFINITY };
        let yard = [[0., 0.], [30., 0.], [30., 30.], [0., 30.]];
        let cut = beside(&yard, &Flat, &at(13.));
        assert!(cut.iter().flatten().all(|p| (p[0] - 24.).abs() >= 3.27), "{cut:?}");
        let left: f64 = cut.iter().map(|p| area(p)).sum();
        assert!((600. ..30. * (30. - 6.54)).contains(&left), "{left}");
        // 땅 위의 선로와 고가, 깊은 터널 곁에서는 예전 그대로다.
        for roof in [15.2, 24., -5.] {
            assert_eq!(beside(&yard, &Flat, &at(roof)), [yard.to_vec()], "{roof}");
        }
    }
    #[test]
    fn facets_keep_the_area_and_stay_on_one_triangle() {
        let rings = vec![
            vec![[-50., -20.], [90., -35.], [120., 80.], [-10., 95.]],
            vec![[10., 10.], [10., 30.], [40., 30.], [40., 10.]],
        ];
        let parts = split(&rings);
        let whole: f64 = parts.iter().map(|p| area(p)).sum();
        assert!((whole - area(&rings[0]) + area(&rings[1])).abs() < 1e-6, "{whole}");
        for p in &parts {
            let [x, z] = [0, 1].map(|k| p.iter().map(|p| p[k]).sum::<f64>() / p.len() as f64);
            let cell = |x: f64, z: f64| ((x / GRID).floor(), (z / GRID).floor(), ((x + z) / GRID).floor());
            for q in p {
                // Drawn a little to the middle, so a point on a border counts as inside.
                assert_eq!(cell(q[0] + (x - q[0]) * 1e-6, q[1] + (z - q[1]) * 1e-6), cell(x, z));
            }
        }
    }
}
