//! Pale metal panels, 1.2 by 0.45 m with open joints, over the walls of the
//! hall at Namwirye (43450, 43455, 43457). One mesh carries its own texture
//! coordinates in metres so that the joints run on round the curved front.
use crate::canvas::{canvas_map, css};
use crate::geom::*;
use crate::material::{Mat, Material, Side, mat};
use crate::scene::geometry::*;
use std::sync::Arc;

const SKIN: Mat = mat("Namwirye panels");
/// Repeat of the picture in metres: two panels by four.
const REPEAT: [f64; 2] = [2.4, 1.8];

#[derive(Default)]
pub struct Cladding {
    points: Vec<f64>,
    uv: Vec<f64>,
}
impl Cladding {
    /// Corners in order round the piece, each with its place on the wall in
    /// metres along and up.
    pub fn quad(&mut self, corners: [(Vector3, [f64; 2]); 4]) {
        for i in [0, 1, 2, 0, 2, 3] {
            let (p, at) = corners[i];
            self.points.extend([p.x, p.y, p.z]);
            self.uv.extend([at[0] / REPEAT[0], at[1] / REPEAT[1]]);
        }
    }
    pub fn finish(self, b: &Batch, color: u32) {
        if !b.kit.has(SKIN) {
            let map = canvas_map(512., 384., |c, w, h| {
                c.set_fill_style(css("#8d908f"));
                c.fill_rect(0., 0., w, h);
                let tones = ["#fbfbf9", "#f5f6f4", "#f8f7f5", "#f2f3f2"].map(css);
                for i in 0..2 {
                    for j in 0..4 {
                        c.set_fill_style(tones[(i * 3 + j) % 4]);
                        c.fill_rect(i as f64 * 256. + 2., j as f64 * 96. + 2., 252., 92.);
                    }
                }
            });
            b.kit.set("Namwirye panels", Material { map: Some(Arc::new(map.repeating())), roughness: 0.5, side: Side::Double, ..Material::standard() });
        }
        let shape = Geometry::from_lists(&[], &self.points, None, Some(&self.uv), None);
        b.add(&Arc::new(shape.compute_vertex_normals().bound()), SKIN, &Matrix4::new(), color);
    }
}
