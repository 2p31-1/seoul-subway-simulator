//! `src/scene/stations/jongno-posts.ts`.
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::way::gap_at;
use std::sync::Arc;

// Concrete posts between the two roads of the first subway section, opened
// in 1974. Jegi-dong (#25321), Sinseol-dong (#24550, #26287), Jongno 5-ga
// (#26037, #2773), Jongno 3-ga (#24915) and Jonggak (#24851, #25868). The
// pitch is estimated from the photographs: the first two stand closer.
fn pitch(line: &str, code: &str) -> Option<f64> {
    match code {
        _ if !line.starts_with("K1") => None,
        "125" | "126" => Some(3.2),
        "129" | "130" | "131" => Some(4.5),
        _ => None,
    }
}

fn round_sign(b: &Batch, st: &Platform) -> Mat {
    let (name, en, code) = (&*st.stop.name, &*st.stop.en, &*st.stop.code);
    let name_of_key = format!("Jongno post {code}");
    let key = mat(&name_of_key);
    if !b.kit.has(key) {
        let map = canvas_map(256., 256., |g, w, _| {
            g.clear_rect(0., 0., w, w);
            for (y, radius, color) in [(128., 126., "#1d2f7c"), (128., 101., "#f4f4f0"), (66., 26., "#1d2f7c")] {
                g.set_fill_style(css(color));
                g.begin_path();
                g.arc(128., y, radius, 0., js::PI * 2.);
                g.fill();
            }
            g.set_text_align(Align::Center);
            g.set_text_baseline(Baseline::Middle);
            for (text, weight, size, y, color, width) in [
                (code, 700, 27., 67., "#ffffff", None),
                (name, 700, 47., 127., "#17181c", Some(176.)),
                (en, 600, 20., 169., "#17181c", Some(158.)),
            ] {
                g.set_fill_style(css(color));
                g.set_font(Font::new(station_font(false, text), weight, size));
                g.fill_text(text, 128., y, width);
            }
        });
        b.kit.set(&name_of_key, Material { map: Some(Arc::new(map)), alpha_test: 0.5, roughness: 0.55, ..Material::standard() });
    }
    b.own_sign(key);
    key
}

pub fn jongno_posts(b: &Batch, st: &Platform, a: f64, z: f64, f: f64, y: f64) {
    let c = &*b.course;
    let Some(step) = pitch(&c.line.code, &st.stop.code) else { return };
    let sign = round_sign(b, st);
    let n = js::floor((z - a - 3.) / step);
    let first = (a + z) / 2. - (n - 1.) * step / 2.;
    let every = js::round(18. / step);
    // Jongno 3-ga closes the space over the doors with satin maroon panels
    // (#271). The lean towards the track is an estimate.
    if st.stop.code == "130" {
        for s in [-1., 1.] {
            let face = |d: f64| (if s < 0. { 0. } else { gap_at(c, d) }) + s * (st.edge + 0.18);
            let panel = [P(s * 0.1, f + 2.94), P(s * 0.09, f + 3.25), P(s * 0.02, y - 0.05)];
            b.sweep_with(Mat::PAINT, a, z, &panel, 0x5f2b3c, 1., 3.2, Sweep { shift: Some(&face), ..Sweep::default() });
        }
    }
    let middle = |d: f64| gap_at(c, d) / 2.;
    let (top, foot) = (y - 0.06, -0.46);
    // The slab rests on a girder with short haunches at every post.
    let girder = [P(-0.21, top), P(-0.21, top - 0.3), P(0.21, top - 0.3), P(0.21, top)];
    b.sweep_with(Mat::CEMENT, a, z, &girder, 0x5d5b59, 2., 3.2, Sweep { shift: Some(&middle), ..Sweep::default() });
    for i in js::range(0., n) {
        let d = first + i * step;
        let x = middle(d);
        b.box_(Mat::CEMENT, d, x, (foot + top) / 2., 0.36, top - foot, 0.52, 0xa4a2a0);
        b.box_(Mat::BASE, d, x, foot + 0.24, 0.372, 0.48, 0.532, 0x3a3938);
        b.box_(Mat::CEMENT, d, x, top - 0.4, 0.36, 0.22, 0.98, 0x6a6866);
        if i % every == js::floor(every / 2.) {
            for s in [-1., 1.] {
                b.face(sign, d, x + s * 0.186, f + 1.72, 0.5, 0.5, s * HALF, 0xffffff, 0.);
            }
        }
    }
}
