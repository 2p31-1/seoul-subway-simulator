use super::{
    BufferGeometry, Curve, Float32BufferAttribute, Shape, Vector2, Vector3, compute_frenet_frames, is_clock_wise, triangulate_shape, v2,
};
use crate::js;

/// Options of `ExtrudeGeometry`. The default has the values of three.js.
pub struct Extrude<'a> {
    pub curve_segments: usize,
    pub steps: usize,
    pub depth: f64,
    pub bevel_enabled: bool,
    pub bevel_thickness: f64,
    /// `bevelThickness - 0.1` when not given.
    pub bevel_size: Option<f64>,
    pub bevel_offset: f64,
    pub bevel_segments: usize,
    /// A path to follow, and whether it is closed.
    pub extrude_path: Option<(&'a dyn Curve<P = Vector3>, bool)>,
}
impl Default for Extrude<'_> {
    fn default() -> Self {
        Self {
            curve_segments: 12,
            steps: 1,
            depth: 1.,
            bevel_enabled: true,
            bevel_thickness: 0.2,
            bevel_size: None,
            bevel_offset: 0.,
            bevel_segments: 3,
            extrude_path: None,
        }
    }
}

fn merge_overlapping_points(points: &mut Vec<Vector2>) {
    let threshold = 1e-10 * 1e-10;
    let mut previous = points[0];
    let mut i = 1;
    while i <= points.len() {
        let index = i % points.len();
        let current = points[index];
        let (dx, dy) = (current.x - previous.x, current.y - previous.y);
        let scale = js::max_of([current.x.abs(), current.y.abs(), previous.x.abs(), previous.y.abs()]);
        if dx * dx + dy * dy <= threshold * scale * scale {
            points.remove(index);
            continue;
        }
        previous = current;
        i += 1;
    }
}

fn bevel_vec(point: Vector2, prev: Vector2, next: Vector2) -> Vector2 {
    let (px, py) = (point.x - prev.x, point.y - prev.y);
    let (nx, ny) = (next.x - point.x, next.y - point.y);
    let prev_sq = px * px + py * py;
    let collinear = px * ny - py * nx;
    let (x, y, shrink);
    if collinear.abs() > js::EPSILON {
        let prev_len = prev_sq.sqrt();
        let next_len = (nx * nx + ny * ny).sqrt();
        let (ax, ay) = (prev.x - py / prev_len, prev.y + px / prev_len);
        let (bx, by) = (next.x - ny / next_len, next.y + nx / next_len);
        let sf = ((bx - ax) * ny - (by - ay) * nx) / (px * ny - py * nx);
        x = ax + px * sf - point.x;
        y = ay + py * sf - point.y;
        let sq = x * x + y * y;
        if sq <= 2. {
            return v2(x, y);
        }
        shrink = (sq / 2.).sqrt();
    } else {
        let same = if px > js::EPSILON {
            nx > js::EPSILON
        } else if px < -js::EPSILON {
            nx < -js::EPSILON
        } else {
            js::sign(py) == js::sign(ny)
        };
        if same {
            (x, y) = (-py, px);
            shrink = prev_sq.sqrt();
        } else {
            (x, y) = (px, py);
            shrink = (prev_sq / 2.).sqrt();
        }
    }
    v2(x / shrink, y / shrink)
}
fn movements(ring: &[Vector2]) -> Vec<Vector2> {
    let n = ring.len();
    (0..n).map(|i| bevel_vec(ring[i], ring[(i + n - 1) % n], ring[(i + 1) % n])).collect()
}

/// `new T.ExtrudeGeometry(shape, options)` with the default UV generator.
#[allow(non_snake_case)]
pub fn ExtrudeGeometry(shape: &Shape, options: Extrude) -> BufferGeometry {
    ExtrudeGeometries(std::slice::from_ref(shape), options)
}
#[allow(non_snake_case)]
pub fn ExtrudeGeometries(shapes: &[Shape], options: Extrude) -> BufferGeometry {
    let out = BufferGeometry::new();
    let (mut vertices, mut uvs) = (vec![], vec![]);
    for shape in shapes {
        extrude(&out, shape, &options, &mut vertices, &mut uvs);
    }
    out.set_attribute("position", Float32BufferAttribute(&vertices, 3))
        .set_attribute("uv", Float32BufferAttribute(&uvs, 2))
        .compute_vertex_normals()
}

fn extrude(scope: &BufferGeometry, shape: &Shape, o: &Extrude, out: &mut Vec<f64>, uvs: &mut Vec<f64>) {
    let (steps, depth) = (o.steps, o.depth);
    let bevel = o.bevel_enabled && o.extrude_path.is_none();
    let (segments, thickness, size, offset) = if bevel {
        (o.bevel_segments, o.bevel_thickness, o.bevel_size.unwrap_or(o.bevel_thickness - 0.1), o.bevel_offset)
    } else {
        (0, 0., 0., 0.)
    };
    let path = o.extrude_path.map(|(p, closed)| (p.get_spaced_points(steps), compute_frenet_frames(p, steps, closed)));

    let (mut contour, mut holes) = shape.extract_points(o.curve_segments);
    if !is_clock_wise(&contour) {
        contour.reverse();
        for hole in &mut holes {
            if is_clock_wise(hole) {
                hole.reverse();
            }
        }
    }
    merge_overlapping_points(&mut contour);
    holes.iter_mut().for_each(merge_overlapping_points);
    let all: Vec<Vector2> = contour.iter().chain(holes.iter().flatten()).copied().collect();
    let vlen = all.len();
    let moves: Vec<Vector2> = movements(&contour).into_iter().chain(holes.iter().flat_map(|h| movements(h))).collect();
    let scaled = |i: usize, s: f64| *all[i].clone().add_scaled_vector(moves[i], s);
    let layer = |t: f64| (thickness * js::cos(t * js::PI / 2.), size * js::sin(t * js::PI / 2.) + offset);

    let mut placed: Vec<Vector3> = vec![];
    let faces = if segments == 0 {
        triangulate_shape(&mut contour, &mut holes)
    } else {
        let mut first = vec![];
        for b in 0..segments {
            let (z, s) = layer(b as f64 / segments as f64);
            for i in 0..vlen {
                let v = scaled(i, s);
                placed.push(Vector3::new(v.x, v.y, -z));
                if b == 0 {
                    first.push(v);
                }
            }
        }
        let mut rest = first.split_off(contour.len());
        let mut expanded: Vec<Vec<Vector2>> = vec![];
        for hole in &holes {
            let tail = rest.split_off(hole.len());
            expanded.push(std::mem::replace(&mut rest, tail));
        }
        triangulate_shape(&mut first, &mut expanded)
    };
    for s in 0..=steps {
        for i in 0..vlen {
            let v = if bevel { scaled(i, size + offset) } else { all[i] };
            placed.push(match &path {
                None if s == 0 => Vector3::new(v.x, v.y, 0.),
                None => Vector3::new(v.x, v.y, depth / steps as f64 * s as f64),
                Some((points, frames)) => *points[s]
                    .clone()
                    .add(*frames.normals[s].clone().multiply_scalar(v.x))
                    .add(*frames.binormals[s].clone().multiply_scalar(v.y)),
            });
        }
    }
    for b in (0..segments).rev() {
        let (z, s) = layer(b as f64 / segments as f64);
        for i in 0..vlen {
            let v = scaled(i, s);
            placed.push(Vector3::new(v.x, v.y, depth + z));
        }
    }

    let start = out.len() / 3;
    let layers = steps + segments * 2;
    let mut lid = |a: usize, b: usize, c: usize| {
        for i in [a, b, c] {
            let v = placed[i];
            out.extend([v.x, v.y, v.z]);
            uvs.extend([v.x, v.y]);
        }
    };
    for f in &faces {
        lid(f[2], f[1], f[0]);
    }
    for f in &faces {
        lid(f[0] + vlen * layers, f[1] + vlen * layers, f[2] + vlen * layers);
    }
    scope.add_group(start, out.len() / 3 - start, 0);

    let start = out.len() / 3;
    let mut offset = 0;
    for ring in std::iter::once(&contour).chain(&holes) {
        for j in (0..ring.len()).rev() {
            let k = if j == 0 { ring.len() - 1 } else { j - 1 };
            for s in 0..layers {
                let a = placed[offset + j + vlen * s];
                let b = placed[offset + k + vlen * s];
                let c = placed[offset + k + vlen * (s + 1)];
                let d = placed[offset + j + vlen * (s + 1)];
                let along_x = (a.y - b.y).abs() < (a.x - b.x).abs();
                for v in [a, b, d, b, c, d] {
                    out.extend([v.x, v.y, v.z]);
                    uvs.extend([if along_x { v.x } else { v.y }, 1. - v.z]);
                }
            }
        }
        offset += ring.len();
    }
    scope.add_group(start, out.len() / 3 - start, 1);
}
