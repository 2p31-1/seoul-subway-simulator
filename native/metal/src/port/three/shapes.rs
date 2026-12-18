//! `ShapeUtils` and `ShapeGeometry`.
use super::{BufferGeometry, Shape, Vector2, earcut::earcut};

/// `ShapeUtils.area`.
pub fn shape_area(contour: &[Vector2]) -> f64 {
    let n = contour.len();
    let mut a = 0.;
    let mut p = n.wrapping_sub(1);
    for q in 0..n {
        a += contour[p].x * contour[q].y - contour[q].x * contour[p].y;
        p = q;
    }
    a * 0.5
}
/// `ShapeUtils.isClockWise`.
pub fn is_clock_wise(points: &[Vector2]) -> bool {
    shape_area(points) < 0.
}
/// `ShapeUtils.triangulateShape`. Drops a repeated last point, also from
/// the lists of the caller.
pub fn triangulate_shape(contour: &mut Vec<Vector2>, holes: &mut [Vec<Vector2>]) -> Vec<[usize; 3]> {
    let trim = |points: &mut Vec<Vector2>| {
        let l = points.len();
        if l > 2 && points[l - 1].equals(points[0]) {
            points.pop();
        }
    };
    trim(contour);
    holes.iter_mut().for_each(trim);
    let mut vertices: Vec<f64> = contour.iter().flat_map(|p| [p.x, p.y]).collect();
    let mut starts = vec![];
    for hole in holes.iter() {
        starts.push(vertices.len() / 2);
        vertices.extend(hole.iter().flat_map(|p| [p.x, p.y]));
    }
    earcut(&vertices, &starts).chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect()
}

/// `new T.ShapeGeometry(shape, curveSegments)`; three.js defaults to 12.
#[allow(non_snake_case)]
pub fn ShapeGeometry(shape: &Shape, curve_segments: usize) -> BufferGeometry {
    shape_geometry(std::slice::from_ref(shape), curve_segments, false)
}
/// With an array of shapes, which adds a group for each.
#[allow(non_snake_case)]
pub fn ShapeGeometries(shapes: &[Shape], curve_segments: usize) -> BufferGeometry {
    shape_geometry(shapes, curve_segments, true)
}
fn shape_geometry(shapes: &[Shape], curve_segments: usize, grouped: bool) -> BufferGeometry {
    let (mut indices, mut vertices, mut uvs, mut groups) = (vec![], vec![], vec![], vec![]);
    for shape in shapes {
        let offset = vertices.len() / 3;
        let start = indices.len();
        let (mut outline, mut holes) = shape.extract_points(curve_segments);
        if !is_clock_wise(&outline) {
            outline.reverse();
        }
        for hole in &mut holes {
            if is_clock_wise(hole) {
                hole.reverse();
            }
        }
        let faces = triangulate_shape(&mut outline, &mut holes);
        for v in outline.iter().chain(holes.iter().flatten()) {
            vertices.extend([v.x, v.y, 0.]);
            uvs.extend([v.x, v.y]);
        }
        indices.extend(faces.iter().flatten().map(|i| i + offset));
        groups.push((start, indices.len() - start));
    }
    let normals: Vec<f64> = (0..vertices.len()).map(|i| if i % 3 == 2 { 1. } else { 0. }).collect();
    let out = BufferGeometry::solid(&indices, &vertices, &normals, &uvs);
    if grouped {
        for (i, (start, count)) in groups.into_iter().enumerate() {
            out.add_group(start, count, i);
        }
    }
    out
}
