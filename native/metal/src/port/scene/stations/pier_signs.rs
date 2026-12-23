//! `src/scene/stations/pier-signs.ts`.
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::geom::{CircleGeometry, Geometry};
use crate::js;
use crate::lines::Stop;
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, HALF};
use crate::scene::korean_signs::station_font;
use std::sync::{Arc, LazyLock};

static DISC: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CircleGeometry(&[0.5, 40.])));

// Round name plates on the piers between the tracks of Line 2, read from
// the car window. A 5 s frame of Nakseongdae shows a white disc in a broad
// green ring, the station number in a green badge, the name and English
// below. Yeoksam and Mullae share the layout.
fn plate(b: &Batch, stop: &Stop) -> Mat {
    let name_of_key = format!("pier-name-{}", stop.code);
    let key = mat(&name_of_key);
    if !b.kit.has(key) {
        let map = canvas_map(512., 512., |p, _, _| {
            p.set_fill_style(css("#2f8f46"));
            p.fill_rect(0., 0., 512., 512.);
            for (y, radius, color) in [(256., 206., "#f3f4f1"), (136., 62., "#2f8f46")] {
                p.set_fill_style(css(color));
                p.begin_path();
                p.arc(256., y, radius, 0., js::PI * 2.);
                p.fill();
            }
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            let text = |s: &str, y: f64, size: f64, w: f64, color: &str| {
                p.set_fill_style(css(color));
                p.set_font(Font::new(station_font(false, s), 600, size));
                p.fill_text(s, 256., y, Some(w));
            };
            text(&stop.code, 139., 62., 100., "#f3f4f1");
            let letters: Vec<String> = stop.name.chars().map(String::from).collect();
            let short = letters.len() < 4;
            text(&letters.join(if short { " " } else { "" }), 268., if short { 104. } else { 78. }, 372., "#1c2025");
            text(&stop.en, 356., 36., 290., "#1c2025");
        });
        b.kit.sign(&name_of_key, &Arc::new(map), 0.62);
    }
    b.own_sign(key);
    key
}

/// One plate on each face of the pier at `d`.
pub fn pier_plates(b: &Batch, stop: &Stop, d: f64, x: f64, half: f64, y: f64, size: f64) {
    let key = plate(b, stop);
    for s in [-1., 1.] {
        b.place_r(&DISC, key, d, x + s * (half + 0.006), y, size, size, 1., 0xffffff, s * HALF, 0., 0.);
    }
}
