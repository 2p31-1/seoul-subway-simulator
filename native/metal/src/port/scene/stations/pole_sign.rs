//! src/scene/stations/pole-sign.ts
use super::house_parts::Site;
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::course::Platform;
use crate::js;
use crate::lines::Stop;
use crate::material::{Mat, mat};
use crate::scene::geometry::Batch;
use crate::scene::korean_signs::station_font;
use std::sync::Arc;

/// The tall name pole at the edge of a station square, blue or near black by
/// station (photographs 20265, 25056, 25263, 28255, 37230 and 52893). Its spot
/// on the square is an estimate. `land` is the ground there above the
/// building's own.
pub fn pole_sign(b: &Batch, st: &Platform, s: &Site, u: f64, v: f64, land: f64) {
    let body = if black(&st.stop) { 0x2a2f38 } else { 0x22509a };
    let key = pole_print(b, &st.stop);
    s.box_(Mat::BASE, u, v, land + 0.55, 1.5, 0.5, 1.7, 0x8d9194);
    s.box_(Mat::PAINT, u, v, land + 4.2, 1.42, 0.36, 5.6, body);
    s.sign(key, u, v + 0.19, land + 4.2, 1.36, 5.52);
    s.sign_back(key, u, v - 0.19, land + 4.2, 1.36, 5.52);
}
fn black(stop: &Stop) -> bool {
    matches!(&*stop.code, "P129" | "P132" | "K125" | "K318")
}
/// The face of the pole, 128 by 520.
pub fn pole_print(b: &Batch, stop: &Stop) -> Mat {
    let ink = if black(stop) { "#2a2f38" } else { "#22509a" };
    let name_of_key = format!("Pole sign {}", stop.code);
    let key = mat(&name_of_key);
    if !b.kit.has(key) {
        let map = canvas_map(128., 520., |g, w, h| {
            g.set_fill_style(css(ink));
            g.fill_rect(0., 0., w, h);
            g.set_fill_style(css("#fff"));
            g.set_text_align(Align::Center);
            g.set_text_baseline(Baseline::Middle);
            let name: Vec<String> = stop.name.chars().chain(['역']).map(String::from).collect();
            let count = name.len() as f64;
            let step = js::min(98., 400. / count);
            for (i, c) in name.iter().enumerate() {
                g.set_font(Font::new(station_font(false, c), 700, js::min(88., step * 0.95)));
                g.fill_text(c, w / 2., 26. + step * (i as f64 + 0.5), Some(w - 16.));
            }
            let y = 26. + step * count + 22.;
            g.set_font(Font::new(station_font(false, &stop.en), 600, 19.));
            g.fill_text(&stop.en, w / 2., y, Some(w - 14.));
            g.fill_text("Station", w / 2., y + 24., Some(w - 14.));
        });
        b.kit.sign(&name_of_key, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}
