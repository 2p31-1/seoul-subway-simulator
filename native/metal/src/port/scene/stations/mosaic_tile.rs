//! Small glass tiles in pale, grey-green and dark green, mixed without a
//! pattern, on the posts of Campus Town. Their order is an estimate.
use crate::canvas::{canvas_map, css};
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::Batch;
use std::sync::Arc;

/// Side of the picture in metres, 16 tiles of about 53 mm (#2176, #2713).
pub const MOSAIC_PITCH: f64 = 0.85;
const NAME: &str = "mosaic-tile";
pub fn mosaic(b: &Batch) -> Mat {
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(256., 256., |p, w, h| {
            const N: u32 = 16;
            let (u, v) = (w / f64::from(N), h / f64::from(N));
            p.set_fill_style(css("#8d9186"));
            p.fill_rect(0., 0., w, h);
            for i in 0..N * N {
                let (column, row) = (i % N, i / N);
                let q = (i * 7919 + row * 3571 + column * row * 127) % 101;
                p.set_fill_style(css(match q {
                    0..44 => "#cdd2bc",
                    44..58 => "#b4bca4",
                    58..76 => "#8a9b86",
                    76..90 => "#5f7166",
                    _ => "#414f49",
                }));
                p.fill_rect(f64::from(column) * u + 1., f64::from(row) * v + 1., u - 2., v - 2.);
            }
        });
        b.kit.set(NAME, Material { map: Some(Arc::new(map.repeating())), roughness: 0.32, ..Material::standard() });
    }
    key
}
