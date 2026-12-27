//! What is drawn, piece by piece, for the tests that ask where things stand. A mesh lies where
//! its corners are and has no instances. Boxes, posts and models have one for each place. A
//! test that looks through only one of the two is blind to the other.
use super::geometry::Batch;
use crate::course::Course;
use crate::geom::{Matrix4, Vector3};
use crate::material::{Mat, Surfaces};
use crate::model::{Draw, Model, Shape};
use std::borrow::Cow;
use std::sync::Arc;

/// A mesh, or one of the places of a box, a post or a model.
pub struct Piece<'a> {
    pub draw: &'a Draw,
    /// Where it was put. None for a mesh.
    pub origin: Option<[f64; 3]>,
    pub points: Vec<Vector3>,
}
impl Piece<'_> {
    /// The levels of its lowest and of its highest point.
    pub fn levels(&self) -> [f64; 2] {
        self.points.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], p| [low.min(p.y), high.max(p.y)])
    }
    pub fn triangles(&self) -> impl Iterator<Item = [Vector3; 3]> + '_ {
        let order = match &self.draw.shape {
            Shape::Standard(g) => match g.whole() {
                Cow::Borrowed(g) => Cow::Borrowed(&g.indices[..]),
                Cow::Owned(g) => Cow::Owned(g.indices),
            },
            Shape::Coach(_) => Cow::Borrowed(&[][..]),
        };
        let count: usize = if order.is_empty() { self.points.len() } else { order.len() };
        let at = move |i: usize| self.points[order.get(i).map_or(i, |k| *k as usize)];
        (0_usize..count / 3_usize).map(move |n| [at(3_usize * n), at(3_usize * n + 1_usize), at(3_usize * n + 2_usize)])
    }
}
/// Everything but the coaches of a train.
pub fn pieces(model: &Model) -> Vec<Piece<'_>> {
    let mut out: Vec<Piece> = vec![];
    for draw in &model.draws {
        let Shape::Standard(g) = &draw.shape else { continue };
        let g = g.whole();
        if draw.instances.is_empty() {
            out.push(Piece { draw, origin: None, points: g.vertices.iter().map(|v| v.p()).collect() });
        }
        for m in draw.instances.iter().map(|i| i.matrix()) {
            let moved = |m: Matrix4| g.vertices.iter().map(move |v| *v.p().apply_matrix4(m)).collect();
            let e = m.elements;
            out.push(Piece { draw, origin: Some([e[12], e[13], e[14]]), points: moved(m) });
        }
    }
    out
}
pub fn points(model: &Model) -> Vec<Vector3> {
    pieces(model).into_iter().flat_map(|p| p.points).collect()
}
/// A box of 0.2 m, and an upright mesh as large, with the middle at `d`, `x` and `y`. A test
/// puts them where nothing may be, to ask itself whether it would see them.
pub fn put(c: &Arc<Course>, kit: &Arc<Surfaces>, [d, x, y]: [f64; 3]) -> [Model; 2] {
    const HALF: f64 = 0.1;
    [false, true].map(|mesh| {
        let b = Batch::new(c, kit, "in the way");
        if mesh {
            let at = |u: f64, v: f64| b.coord(d, x + u, y + v);
            b.quad(Mat::PAINT, at(-HALF, -HALF), at(HALF, -HALF), at(HALF, HALF), at(-HALF, HALF), 0xffffff_u32, 1.0_f64);
        } else {
            b.box_(Mat::PAINT, d, x, y, 2.0_f64 * HALF, 2.0_f64 * HALF, 2.0_f64 * HALF, 0xffffff_u32);
        }
        b.finish()
    })
}

/// Both kinds are found, and where they were put.
#[test]
fn boxes_and_meshes_are_both_seen() {
    let b = super::storefronts::testing::batch();
    let at = b.coord(500.0_f64, 3.0_f64, 1.0_f64);
    for (i, model) in put(&b.course, &b.kit, [500.0_f64, 3.0_f64, 1.0_f64]).iter().enumerate() {
        let all = pieces(model);
        assert_eq!(all.len(), 1_usize);
        assert_eq!(all[0].origin.is_some(), i == 0_usize);
        assert!(all[0].triangles().count() >= 2_usize);
        let far: f64 = all[0].points.iter().map(|p| (p.x - at.x).hypot(p.z - at.z).max((p.y - at.y).abs())).fold(0.0_f64, f64::max);
        assert!((0.09_f64..0.15_f64).contains(&far), "{far}");
        let [low, high] = all[0].levels();
        assert!((high - low - 0.2_f64).abs() < 0.001_f64, "{low} {high}");
    }
}
