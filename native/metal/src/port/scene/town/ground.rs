//! Concrete, asphalt, soil and grass laid on the terrain of a tile.
use super::data::{Cover, Plot};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Surfaces, mat};
use crate::model::{Draw, Instance};
use crate::scene::campus::Floor;
use crate::scene::geometry::Batch;
use crate::scene::land::Land;
use crate::scene::street_finish::{ASPHALT, MARKING, PAINTED};
use std::sync::Arc;

type Point = [f64; 2];
const GROUND: Mat = mat("Town ground");
const COVER: Mat = mat("Town cover");
const LINES: Mat = mat("Town lines");
/// Copies of the street surfaces. They follow the rain with the streets.
pub const SURFACES: [Mat; 3] = [GROUND, COVER, LINES];
/// The terrain is made of right triangles with sides of 32 m.
const GRID: f64 = 32.;

/// Five centimetres are too little to tell two surfaces apart from 200 m on,
/// so each layer is also drawn a little nearer than the one below.
fn surfaces(kit: &Surfaces) {
    struct Ready;
    kit.memo.get(|| {
        for (name, from, layer) in [("Town ground", ASPHALT, 1.), ("Town cover", ASPHALT, 2.), ("Town lines", PAINTED, 3.)] {
            kit.set(name, Material { polygon_offset: Some([-layer, -4. * layer]), ..(*kit.material(from)).clone() });
        }
        Ready
    });
}

/// Cut a convex polygon where the plane `axis(p) = k` crosses it.
fn halve(polygon: &[Point], axis: fn(Point) -> f64, k: f64) -> [Vec<Point>; 2] {
    let (mut low, mut high) = (Vec::with_capacity(polygon.len() + 1), Vec::with_capacity(polygon.len() + 1));
    let mut a = *polygon.last().unwrap();
    for &b in polygon {
        let (s, t) = (axis(a) - k, axis(b) - k);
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

/// One paved or planted surface of a tile.
struct Sheet {
    geometry: Geometry,
    color: u32,
    material: Mat,
}
impl Sheet {
    fn new(material: Mat, color: u32) -> Self {
        Self { geometry: Geometry { has: Has { normal: true, uv: true, color: false }, ..Geometry::default() }, color, material }
    }
    /// A convex polygon at a height over the ground.
    fn lay(&mut self, polygon: &[Point], land: &dyn Land, floor: Floor, rise: f64) {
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
        // Nothing covers the mouth of a tunnel or an open cutting.
        if floor(x, z, 1., 1., 0.) > land.ground(x, z) - 0.25 {
            return;
        }
        for p in polygon {
            // Negative U selects paving in map metres.
            g.vertices.push(Vertex::at([p[0], land.ground(p[0], p[1]) + rise, p[1]], [-1., 0.]));
        }
        for i in 1..polygon.len() as u32 - 1 {
            // Seen from above, a positive area runs clockwise.
            let (b, c) = if area > 0. { (first + i + 1, first + i) } else { (first + i, first + i + 1) };
            g.indices.extend([first, b, c]);
        }
    }
    fn finish(self, b: &Batch) {
        if self.geometry.indices.is_empty() {
            return;
        }
        let shape = Arc::new(self.geometry.compute_vertex_normals().bound());
        let mut draw = Draw::instanced(&shape, self.material, vec![Instance::new(&Matrix4::new(), color(self.color).to_array())]);
        draw.receive_shadow = true;
        b.push(draw);
    }
}
/// Material, colour and height of a cover. Those of the second layer lie on
/// the concrete, below the carriageways at 19 cm.
fn finish(cover: Cover) -> (usize, f64) {
    match cover {
        Cover::Floor => (0, 0.05),
        Cover::Alley => (1, 0.1),
        Cover::Parking => (2, 0.1),
        Cover::Soil => (3, 0.1),
        Cover::Lawn => (4, 0.1),
        Cover::Beds => (5, 0.1),
        Cover::Pitch => (6, 0.1),
    }
}
pub fn draw(b: &Batch, plot: &Plot, land: &dyn Land, floor: Floor) {
    surfaces(&b.kit);
    let mut sheets = [
        (GROUND, 0xe9e6de),
        (COVER, 0xb9babb),
        (COVER, 0xa4a6a8),
        (COVER, 0xcbb084),
        (COVER, 0x8aa35c),
        (COVER, 0x9b7d56),
        (COVER, 0xe3c795),
    ]
    .map(|(material, color)| Sheet::new(material, color));
    for (cover, rings) in &plot.covers {
        let (sheet, rise) = finish(*cover);
        for polygon in split(rings) {
            sheets[sheet].lay(&polygon, land, floor, rise);
        }
    }
    sheets.into_iter().for_each(|s| s.finish(b));
    // White lines at the sides and the head of every parking space.
    for &[x, z, angle] in &plot.stalls {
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
