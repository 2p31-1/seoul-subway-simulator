//! Bricks in several tones of ochre with pale joints, as on the station
//! building of Uncheon (36947, 19318).
use crate::canvas::{canvas_map, css};
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::{Batch, WHITE, random};
use crate::scene::stations::house_parts::{Site, Spot};
use std::sync::Arc;

/// Metres of wall on the map: eight bricks of 20 cm by twenty courses of 8 cm.
const SPAN: f64 = 1.6;
const OCHRE: [&str; 6] = ["#c99c5c", "#d3aa6c", "#bd8a4d", "#dcbf8c", "#c4935a", "#ad7844"];

fn bricks(b: &Batch) -> Mat {
    const NAME: &str = "mixed-brick";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let rng = random(36947.);
        let map = canvas_map(512., 512., |p, w, h| {
            let (long, high) = (w / 8., h / 20.);
            p.set_fill_style(css("#cdbf9f"));
            p.fill_rect(0., 0., w, h);
            for row in js::range(0., 20.) {
                let shift = if row % 2. == 0. { 0. } else { 0.5 };
                let first: Vec<_> = (0..8).map(|_| OCHRE[js::floor(rng.next() * 6.) as usize]).collect();
                // The brick cut by the right edge goes on at the left one.
                for i in -1..8_i32 {
                    p.set_fill_style(css(first[i.rem_euclid(8) as usize]));
                    p.fill_rect((i as f64 + shift) * long + 1.4, row * high + 1.4, long - 2.8, high - 2.8);
                }
            }
        });
        b.kit.set(NAME, Material { map: Some(Arc::new(map.repeating())), roughness: 0.88, ..Material::standard() });
    }
    key
}
/// Four walls around a plan, from `low` to `high`, on a plain core that casts
/// the shadow.
pub fn brick_block(s: &Site, [u, w]: [f64; 2], [p, q]: [f64; 2], [low, high]: [f64; 2]) {
    let key = bricks(s.b);
    s.box_(Mat::BASE, (u + w) / 2., (p + q) / 2., (low + high) / 2., w - u - 0.02, q - p - 0.02, high - low - 0.02, 0xc79d63);
    let corners = [[u, q], [w, q], [w, p], [u, p], [u, q]];
    for i in 1..corners.len() {
        let ([a, b], [c, d]) = (corners[i - 1], corners[i]);
        let at: [Spot; 4] = [[a, b, low], [c, d, low], [c, d, high], [a, b, high]];
        let [e, f, g, h] = at.map(|spot| s.at(spot));
        s.b.quad(key, e, f, g, h, WHITE, SPAN);
    }
}
/// One face along the track, between two distances.
pub fn brick_face(b: &Batch, [from, to]: [f64; 2], x: f64, [low, high]: [f64; 2]) {
    let key = bricks(b);
    b.quad(key, b.coord(from, x, low), b.coord(to, x, low), b.coord(to, x, high), b.coord(from, x, high), WHITE, SPAN);
}
