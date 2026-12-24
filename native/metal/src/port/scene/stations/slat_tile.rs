//! Upright tiles in pairs between deep dark joints, in courses of about .36 m
//! (#6093 at Bupyeong Market). Sizes are estimates.
use crate::canvas::{canvas_map, css, hex};
use crate::geom::{CylinderGeometry, Geometry};
use crate::js::{self, PI};
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::Batch;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

const NAME: &str = "slat-tile";
pub fn slats(b: &Batch) -> Mat {
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(256., 256., |p, w, h| {
            p.set_fill_style(css("#4f463a"));
            p.fill_rect(0., 0., w, h);
            // Rows of the picture run up the wall: a sweep counts across its profile.
            for (i, v) in [250u32, 240, 246, 236, 252, 242].into_iter().enumerate() {
                p.set_fill_style(hex(v * 0x10101));
                p.fill_rect(4., i as f64 * h / 6. + if i % 2 == 1 { 2. } else { 8. }, w - 8., h / 6. - 10.);
            }
        });
        b.kit.set(NAME, Material { map: Some(Arc::new(map.repeating())), roughness: 0.36, ..Material::standard() });
    }
    key
}

/// Unit post faced with those tiles, standing upright. Whole tiles go round.
pub fn slat_shaft(radius: f64, height: f64) -> Arc<Geometry> {
    static SHAFTS: LazyLock<Mutex<HashMap<(u64, u64), Arc<Geometry>>>> = LazyLock::new(Mutex::default);
    let around = js::round(2. * PI * radius / 0.42);
    let up = height / 0.36;
    let mut shafts = SHAFTS.lock().unwrap();
    let shaft = shafts.entry((around.to_bits(), up.to_bits())).or_insert_with(|| {
        let mut shape = CylinderGeometry(&[0.5, 0.5, 1., 28., 1.]);
        for v in &mut shape.vertices {
            let [x, y] = v.uv;
            v.uv = [y * up as f32, x * around as f32];
        }
        Arc::new(shape.bound())
    });
    shaft.clone()
}
