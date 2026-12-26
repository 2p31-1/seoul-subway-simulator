//! src/scene/stations/metro-kit.ts
//!
//! Fittings that return on the platforms of the older sections of Lines 3 and
//! 4: Samgakji (#20129), Suyu (#20119), Nambu Bus Terminal (#20114), Daecheong
//! (#18761) and Nokbeon (#4688). They are a common set. Where each one stands
//! along a platform is an estimate, see docs/seoul-line34-platforms.md.
use super::fire_case::{Coat, fire_case};
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, HALF, WHITE};
use crate::scene::korean_signs::station_font;
use crate::texture::Texture;
use std::sync::Arc;

pub fn metro_kit(route: &str, code: &str) -> bool {
    let n: u32 = code.parse().unwrap_or(0);
    route == "K3" && (320..=349).contains(&n) || route == "K4" && (413..=434).contains(&n) && n != 431
}
const NOTICE: Mat = mat("metro-notice");
const SOS: Mat = mat("metro-sos");
fn sos_print() -> Texture {
    canvas_map(128., 512., |p, _, _| {
        let write = |s: &str, x: f64, y: f64, weight: u16, size: f64, width: Option<f64>| {
            p.set_font(Font::new(station_font(false, "비상"), weight, size));
            p.fill_text(s, x, y, width);
        };
        p.set_fill_style(css("#b02a2c"));
        p.fill_rect(0., 0., 128., 512.);
        p.set_fill_style(css("#f6f4f0"));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        write("SOS", 64., 52., 800, 46., Some(112.));
        p.fill_rect(16., 96., 96., 4.);
        for (i, c) in ["비", "상", "전", "화"].into_iter().enumerate() {
            write(c, 64., 150. + i as f64 * 52., 700, 40., None);
        }
        p.set_fill_style(css("#d8dadb"));
        p.fill_rect(20., 372., 88., 116.);
        p.set_fill_style(css("#2a2d30"));
        p.begin_path();
        p.arc(64., 410., 20., 0., PI * 2.);
        p.fill();
        for i in js::range(0., 3.) {
            p.fill_rect(38., 444. + i * 13., 52., 6.);
        }
    })
}
fn notice_print() -> Texture {
    canvas_map(1024., 340., |p, _, _| {
        p.set_fill_style(css("#c9cccd"));
        p.fill_rect(0., 0., 1024., 340.);
        p.set_fill_style(css("#26407e"));
        p.fill_rect(0., 0., 1024., 58.);
        p.set_fill_style(css("#f6f6f2"));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_font(Font::new(station_font(false, "안내"), 700, 34.));
        p.fill_text("고객 안내 게시판", 512., 31., Some(420.));
        // Five plain sheets: a coloured head or picture field over lines of text.
        let sheets =
            [("#f4f3ee", "#3f7f9c"), ("#ecd9b4", "#c4703a"), ("#f4f3ee", "#5b8a55"), ("#dfe7ea", "#7b4a78"), ("#f4f3ee", "#2f5f9a")];
        for (i, (paper, hue)) in sheets.into_iter().enumerate() {
            let x = 22. + i as f64 * 199.;
            let picture = i % 2 != 0;
            p.set_fill_style(css(paper));
            p.fill_rect(x, 74., 184., 250.);
            p.set_fill_style(css(hue));
            p.fill_rect(x, 74., 184., if picture { 118. } else { 44. });
            p.set_fill_style(css("#6b7073"));
            for (j, y) in js::upto(if picture { 210. } else { 138. }, 306., 17.).enumerate() {
                p.fill_rect(x + 16., y, if j % 4 == 3 { 92. } else { 152. }, 5.);
            }
        }
    })
}
fn prints(b: &Batch, key: Mat) -> Mat {
    if !b.kit.has(key) {
        if key == SOS {
            b.kit.sign("metro-sos", &Arc::new(sos_print()), 0.8);
        } else {
            b.kit.sign("metro-notice", &Arc::new(notice_print()), 0.62);
        }
    }
    b.own_sign(key);
    key
}
/// Notice board on the wall. s points from the wall to the platform.
pub fn notice_board(b: &Batch, d: f64, x: f64, y: f64, s: f64) {
    b.box_(Mat::STEEL, d, x + s * 0.03, y, 0.05, 1.03, 3.03, 0xa9adaf);
    b.face(prints(b, NOTICE), d, x + s * 0.062, y, 2.96, 0.98, s * HALF, WHITE, 0.);
}
/// Recessed hydrant door with its red lamp, and an extinguisher on the floor.
pub fn hydrant(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    fire_case(b, d, x, s, f, Coat::Steel, [0.84, 1.42, 0.2]);
    extinguisher(b, d + 0.62, x + s * 0.17, f);
}
pub fn extinguisher(b: &Batch, d: f64, x: f64, f: f64) {
    b.pole(Mat::PAINT, d, x, f + 0.03, 0.13, 0.06, 0x2b2c2e);
    b.pole(Mat::PAINT, d, x, f + 0.29, 0.078, 0.46, 0xb3272a);
    b.pole(Mat::PAINT, d, x, f + 0.55, 0.035, 0.08, 0x2b2c2e);
    b.box_(Mat::BASE, d, x, f + 0.33, 0.16, 0.13, 0.06, 0xe9e7e0);
    // Lever over the neck and the hose that hangs down one side.
    b.box_(Mat::STEEL, d, x, f + 0.605, 0.03, 0.02, 0.15, 0xb9bcbc);
    b.rod(Mat::RUBBER, b.coord(d + 0.03, x, f + 0.58), b.coord(d + 0.1, x, f + 0.45), 0.011, 0x1b1c1e, 0.);
    b.rod(Mat::RUBBER, b.coord(d + 0.1, x, f + 0.45), b.coord(d + 0.095, x, f + 0.16), 0.011, 0x1b1c1e, 0.);
}
/// Red and grey pillar with the emergency telephone.
pub fn sos_pillar(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    b.box_(Mat::STEEL, d, x + s * 0.17, f + 0.9, 0.3, 1.8, 0.38, 0x8d9294);
    b.box_(Mat::PAINT, d, x + s * 0.33, f + 0.9, 0.02, 1.72, 0.36, 0xa8302c);
    b.face(prints(b, SOS), d, x + s * 0.343, f + 1.12, 0.33, 1.24, s * HALF, WHITE, 0.);
    b.box_(Mat::PAINT, d, x + s * 0.2, f + 2.16, 0.38, 0.38, 0.04, 0xb52a2e);
    b.box_(Mat::STEEL, d, x + s * 0.05, f + 2.16, 0.1, 0.05, 0.03, 0x8d9294);
}
/// Blue cabinet with smoke hoods and first aid, behind two glazed doors.
pub fn relief_locker(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    b.box_(Mat::PAINT, d, x + s * 0.23, f + 0.92, 0.44, 1.8, 1.02, 0x2f5f9e);
    for o in [-0.25, 0.25] {
        b.box_(Mat::GLASS, d + o, x + s * 0.455, f + 1.14, 0.012, 1.06, 0.42, 0x8fb0c8);
        for (h, color) in [(0.82, 0xd9d6c8), (1.16, 0xc9863a), (1.5, 0xb7c3cb)] {
            b.box_(Mat::BASE, d + o, x + s * 0.452, f + h, 0.006, 0.16, 0.36, color);
        }
    }
    b.box_(Mat::PAINT, d, x + s * 0.456, f + 0.32, 0.014, 0.42, 0.94, 0x274f86);
    b.box_(Mat::LIGHT, d, x + s * 0.456, f + 1.75, 0.014, 0.1, 0.94, 0xe6ebee);
}
/// What stands in one 4.7 m bay of the wall behind a side platform. `slot`
///  counts the bays along increasing kilometres, `name` is the foot of a
///  name board in the bay.
#[allow(clippy::too_many_arguments)]
pub fn wall_kit(b: &Batch, slot: f64, d: f64, x: f64, s: f64, f: f64, name: Option<f64>, dir: f64) {
    // Benches stand below bays 4 and 8 on either side of the middle.
    if let Some(name) = name.filter(|_| slot % 4. != 0. && slot % 2. == 0.) {
        notice_board(b, d, x, name - 0.52, s);
    }
    let joint = d + 2.35 * dir;
    if slot == 2. || slot == -7. || slot == 9. {
        hydrant(b, joint, x, s, f);
    } else if slot == 5. || slot == -4. {
        sos_pillar(b, joint, x, s, f);
    } else if slot == -6. {
        relief_locker(b, joint, x, s, f);
    }
}
