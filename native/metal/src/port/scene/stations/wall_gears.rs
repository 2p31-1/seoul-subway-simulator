//! Tiles with a toothed ring on the walls of Bulgwang.
use crate::canvas::{Pen, canvas_map, css};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Surfaces, mat};
use crate::scene::geometry::*;
use std::sync::Arc;

const GEARS: Mat = mat("wall-gears");
/// Side of one printed tile, two of the plain ones (#3313).
const SIDE: f64 = 0.4;

fn gear(p: &Pen, w: f64, h: f64) {
    p.clear_rect(0., 0., w, h);
    p.set_stroke_style(css("#2b2119"));
    p.set_line_width(w * 0.035);
    let (x, y) = (w / 2., h / 2.);
    for r in [0.17, 0.29] {
        p.begin_path();
        p.arc(x, y, w * r, 0., PI * 2.);
        p.stroke();
    }
    // Twelve round teeth around the outer ring.
    for i in 0..12 {
        let a = i as f64 * PI / 6.;
        p.begin_path();
        p.arc(x + js::cos(a) * w * 0.33, y + js::sin(a) * w * 0.33, w * 0.075, a - PI / 2., a + PI / 2.);
        p.stroke();
    }
}
struct Installed;
fn gear_material(kit: &Surfaces) {
    kit.memo.peek(|| {
        let map = canvas_map(128., 128., gear).repeating();
        kit.set("wall-gears", Material { map: Some(Arc::new(map)), alpha_test: 0.4, roughness: 0.4, ..Material::standard() });
        Installed
    });
}
/// `d` and `y` are the lower corner nearest the start of the line. `out` points
/// from the wall to the reader. The print is the same from both sides.
pub fn wall_gear(b: &Batch, d: f64, x: f64, y: f64, out: f64, tone: Color) {
    gear_material(&b.kit);
    let x = x + out * 0.002;
    let o = b.coord(d, x, y);
    let (east, front) = (b.coord(d + 1., x, y) - o, b.coord(d, x + out, y) - o);
    // From the left of the reader to the right, so the face looks at them.
    let (p, q) = if v3(0., 1., 0.).cross(front).dot(east) >= 0. { (d, d + SIDE) } else { (d + SIDE, d) };
    b.quad(GEARS, b.coord(p, x, y), b.coord(q, x, y), b.coord(q, x, y + SIDE), b.coord(p, x, y + SIDE), tone, SIDE);
}
