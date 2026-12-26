//! Fixed signs can coexist at different points of a shared platform. The caller
//! selects their locations and the active stopping point independently.
use super::*;
use crate::canvas::{Align, Baseline, Font, LATIN, Pen, canvas_map, hex};
use crate::geom::{CircleGeometry, CylinderGeometry, rgb};
use crate::material::{Material, Side, WEB_LOOK, mat};
use crate::scene::korean_signs::station_font;
use crate::scene::stop_guide::stop_plate;

#[derive(Clone, Copy, Debug)]
pub enum StopMarker<'a> {
    Wall,
    Rail(&'a str),
    Floor,
    Disc,
}

#[derive(Clone, Copy, Debug)]
pub enum Boarding {
    /// A separate floor decal for each formation at this door.
    Door { car: u8, door: u8 },
    /// On a door beyond the stopping range of this formation.
    NoStop,
    /// Upright sign at the last served door. `remaining` is the unused
    /// rear length in cars, e.g. 4 for a 6-car train on a 10-car platform.
    Boundary { remaining: u8 },
    /// Show the length of the approaching train.
    Display,
}

// Names include the printed information, not the random finish or the
// player's train. Two lengths of the same route must never share a drawing.
pub(super) fn print(b: &Batch, name: &str, w: f64, h: f64, light: f64, draw: impl FnOnce(&Pen, f64, f64)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        let map = Arc::new(canvas_map(w, h, draw));
        b.kit.sign(name, &map, light);
        b.kit.edit(key, false, |m| m.side = Side::Front);
    }
    b.own_sign(key);
    key
}

/// `print` for what has no light of its own, or it glows at night. `day` stands
/// for `light` there. The web leaves these unlit.
#[allow(clippy::too_many_arguments)]
pub(super) fn matte(b: &Batch, name: &str, w: f64, h: f64, light: f64, day: f64, draw: impl FnOnce(&Pen, f64, f64)) -> Mat {
    if WEB_LOOK {
        return print(b, name, w, h, light, draw);
    }
    let key = mat(name);
    if !b.kit.has(key) {
        let map = Some(Arc::new(canvas_map(w, h, draw)));
        b.kit.set_apart(name, Material { map, color: rgb(day, day, day), roughness: 0.64, ..Material::standard() });
    }
    b.own_sign(key);
    key
}

fn steel(seed: u32) -> u32 {
    [0x838784, 0x919495, 0x858889, 0x797f80][(seed & 3) as usize]
}

// Seoul council transportation committee, 2022-11-08, remarks on lines 1–4
// (black plate about 300 × 500 mm). SR 토목 일반, table 8-14, for the 400 ×
// 500 wall plate, 1000 × 160 centre plate and 360 mm EMU disc.
// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=260
// Brackets, post and foot dimensions estimated. Face artwork follows stop_guide.
/// Centre of the rear mounting surface for wall plates. For the floor plate
/// and the post, p is the footprint centre at grade. Local +Z faces the cab.
/// Returns the size of the local envelope in metres.
pub fn stop_marker(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, cars: u8, kind: StopMarker<'_>) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let near = matches!(lod, Lod::Near);
    let metal = steel(seed);
    let name = format!("props-stop-{kind:?}-{cars}");
    match kind {
        StopMarker::Wall | StopMarker::Rail(_) => {
            let (width, station, rail) = match kind {
                StopMarker::Rail(station) => (0.4, station, true),
                _ => (0.3, "", false),
            };
            let key = matte(b, &name, width * 800., 400., 0.83, 0.92, |pen, w, h| {
                stop_plate(pen, w, h, station, cars as f64, false, rail);
            });
            // Two short channels behind the folded lip, four inset fixing heads.
            if near {
                for s in [-1., 1.] {
                    f.block(0., s * 0.175, 0.016, width - 0.052, 0.038, 0.032, 0x44494c);
                    f.block(s * (width / 2. - 0.004), 0., 0.025, 0.008, 0.5, 0.016, metal);
                    for t in [-1., 1.] {
                        let x = s * (width / 2. - 0.015);
                        f.block(x, t * 0.236, 0.044, 0.009, 0.009, 0.004, 0xb8bdbc);
                        f.face(x, t * 0.236, 0.0465, 0.005, 0.0015, 0x3b3c3e);
                    }
                }
            } else {
                f.block(0., 0., 0.016, width - 0.04, 0.39, 0.032, 0x44494c);
            }
            f.block(0., 0., 0.037, width + 0.006, 0.506, 0.01, metal);
            f.panel(key, 0., 0., 0.043, width, 0.5, 0xffffff);
            v3(width + 0.006, 0.506, 0.047)
        }
        StopMarker::Floor => {
            let key = matte(b, &name, 800., 128., 0.85, 0.94, |pen, w, h| {
                pen.set_fill_style(hex(0xfffef5));
                pen.fill_rect(0., 0., w, h);
                pen.set_text_align(Align::Center);
                pen.set_text_baseline(Baseline::Middle);
                pen.set_fill_style(hex(0xc1161c));
                pen.set_font(Font::new(LATIN, 800, h * 0.95));
                pen.fill_text(&cars.to_string(), w * 0.5, h * 0.48, w * 0.55);
            });
            f.block(0., 0.005, 0., 1.012, 0.01, 0.172, metal);
            f.pad(key, 0., 0.011, 0., 1., 0.16, 0xffffff);
            if near {
                for s in [-1., 1.] {
                    for t in [-1., 1.] {
                        f.floor(0.475 * s, 0.012, t * 0.055, 0.012, 0.012, metal);
                    }
                }
            }
            v3(1.012, 0.012, 0.172)
        }
        StopMarker::Disc => {
            static POST: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 8.]).bound()));
            static BACK: LazyLock<Arc<Geometry>> =
                LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 32.]).rotate_x(js::PI / 2.).bound()));
            static BACK_MID: LazyLock<Arc<Geometry>> =
                LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 14.]).rotate_x(js::PI / 2.).bound()));
            static FACE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CircleGeometry(&[0.5, 32.]).bound()));
            static FACE_MID: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CircleGeometry(&[0.5, 14.]).bound()));
            let key = matte(b, &name, 256., 256., 0.83, 0.92, |pen, w, h| {
                stop_plate(pen, w, h, "", cars as f64, true, false);
            });
            let body = f.at(0., 1., 0.042);
            let face = f.at(0., 1., 0.052);
            b.solid(&POST, Mat::STEEL, p.x, p.y + 0.535, p.z, 0.052, 1.07, 0.052, metal, yaw);
            let back = if near { &*BACK } else { &*BACK_MID };
            let front = if near { &*FACE } else { &*FACE_MID };
            b.solid(back, Mat::BASE, body.x, body.y, body.z, 0.366, 0.366, 0.018, metal, yaw);
            b.solid(front, key, face.x, face.y, face.z, 0.36, 0.36, 1., 0xffffff, yaw);
            if near {
                f.block(0., 0.012, 0., 0.168, 0.024, 0.168, 0x606566);
                for s in [-1., 1.] {
                    for t in [-1., 1.] {
                        f.block(s * 0.058, 0.031, t * 0.058, 0.018, 0.014, 0.018, metal);
                    }
                }
                f.block(0., 1.074, 0., 0.052, 0.008, 0.052, 0x484e50);
                for y in [0.91, 1.04] {
                    f.block(0., y, 0.026, 0.16, 0.023, 0.014, 0x545c60);
                    f.block(0., y, -0.025, 0.059, 0.023, 0.009, 0x585f62);
                    for s in [-1., 1.] {
                        f.block(0.027 * s, y, 0., 0.005, 0.023, 0.05, 0x616b6d);
                    }
                }
            } else {
                f.block(0., 0.96, 0.026, 0.06, 0.16, 0.014, metal);
            }
            v3(0.366, 1.183, 0.168)
        }
    }
}

pub(super) fn label(pen: &Pen, value: &str, x: f64, y: f64, width: f64, size: f64, ink: u32) {
    pen.set_text_align(Align::Center);
    pen.set_text_baseline(Baseline::Middle);
    pen.set_font(Font::new(station_font(false, value), 800, size));
    pen.set_fill_style(hex(ink));
    pen.fill_text(value, x, y, width);
}

// A tall white boundary sign with a blue rim and a red warning, and
// a red car count on an LED display, are visible in photos 4 and 5 at
// https://brunch.co.kr/@bigstar102/174 (Line 4 / Suin–Bundang).
// Door/floor graphics are interpretations. All housing sizes estimated.
/// Local +Z points towards passengers. Door and Boundary use a ground
/// anchor at the middle of the footprint. NoStop and Display use the
/// centre of their rear surface. Returns local width, height and depth.
pub fn boarding(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, cars: u8, kind: Boarding) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let near = matches!(lod, Lod::Near);
    let metal = steel(seed);
    let name = format!("props-boarding-{kind:?}-{cars}");
    let length = format!("{cars}량");
    match kind {
        Boarding::Door { car, door } => {
            let key = matte(b, &name, 448., 144., 0.81, 0.9, |pen, w, h| {
                pen.set_fill_style(hex(0xf7f6ee));
                pen.fill_rect(0., 0., w, h);
                pen.set_fill_style(hex(0x164568));
                pen.fill_rect(4., 4., w - 8., h - 8.);
                pen.set_fill_style(hex(0xf7f6ee));
                pen.fill_rect(143., 8., w - 151., h - 16.);
                label(pen, &length, 73., 51., 114., 59., 0xfffffc);
                label(pen, "타는 곳", 73., 106., 110., 29., 0xfffffc);
                label(pen, &format!("{car}-{door}"), 292., 72., 255., 115., 0x10283e);
            });
            // A printed decal under clear film, with no raised lip in the walkway.
            f.pad(key, 0., 0.003, 0., 0.56, 0.18, 0xffffff);
            v3(0.56, 0.003, 0.18)
        }
        Boarding::NoStop => {
            let key = matte(b, &name, 512., 160., 0.87, 1., |pen, w, h| {
                pen.set_fill_style(hex(0xb32128));
                pen.fill_rect(0., 0., w, h);
                pen.set_fill_style(hex(0xfff9f2));
                pen.fill_rect(5., 5., w - 10., h - 10.);
                pen.set_fill_style(hex(0xb32128));
                pen.fill_rect(11., 11., 119., h - 22.);
                label(pen, &length, 70., 80., 100., 68., 0xffffff);
                label(pen, "이 위치에는", 317., 49., 338., 57., 0x202b38);
                label(pen, "서지 않습니다", 317., 111., 338., 57., 0xad181d);
            });
            f.panel(key, 0., 0., 0.003, 0.512, 0.16, 0xffffff);
            v3(0.512, 0.16, 0.003)
        }
        Boarding::Boundary { remaining } => {
            let key = matte(b, &name, 320., 960., 0.85, 1., |pen, w, h| {
                pen.set_fill_style(hex(0x18427a));
                pen.fill_rect(0., 0., w, h);
                pen.set_fill_style(hex(0xf8f8f4));
                pen.fill_rect(8., 8., w - 16., h - 16.);
                for (i, line) in [length.as_str(), "열차는", "여기까지만", "정차합니다"].iter().enumerate() {
                    label(pen, line, 160., 126. + 91. * i as f64, 260., 65., 0x0b295a);
                }
                label(pen, &format!("뒤쪽 {remaining}량"), 160., 565., 266., 67., 0xbc2523);
                label(pen, "정차 안 함", 160., 673., 266., 67., 0xbc2523);
                // A formation diagram replaces the operator's mark.
                let total = f64::from(cars) + f64::from(remaining);
                let pitch = 264. / total.max(1.);
                for i in 0..(u16::from(cars) + u16::from(remaining)) {
                    let color = if i < cars as u16 { 0x164579 } else { 0xc5c9ce };
                    pen.set_fill_style(hex(color));
                    pen.fill_rect(28. + pitch * i as f64, 856., pitch * 0.88, 24.);
                }
            });
            f.block(0., 0.026, 0., 0.62, 0.052, 0.17, 0x3d4246);
            f.block(0., 0.936, 0., 0.6, 1.768, 0.046, 0x1a365a);
            f.panel(key, 0., 0.936, 0.025, 0.586, 1.754, 0xffffff);
            if near {
                for s in [-1., 1.] {
                    f.block(0.295 * s, 0.936, -0.006, 0.012, 1.768, 0.06, 0x294878);
                    f.block(0.25 * s, 0.051, 0., 0.07, 0.032, 0.066, metal);
                    f.block(0., 0.936 + s * 0.72, -0.037, 0.58, 0.03, 0.028, metal);
                }
            }
            v3(0.62, 1.82, 0.17)
        }
        Boarding::Display => {
            let key = print(b, &name, 768., 128., 1.2, |pen, w, h| {
                pen.set_fill_style(hex(0x101313));
                pen.fill_rect(0., 0., w, h);
                label(pen, "이번 열차", 201., 64., 365., 91., 0xffa226);
                label(pen, &length, 491., 64., 184., 96., 0xff3541);
                label(pen, "편성", 669., 64., 158., 86., 0x88dd42);
                // Mask the letters with the unlit seams of the LED matrix.
                pen.set_fill_style(hex(0x101313));
                for x in (0..768).step_by(4) {
                    pen.fill_rect(x as f64, 0., 1., h);
                }
                for y in (0..128).step_by(4) {
                    pen.fill_rect(0., y as f64, w, 1.);
                }
            });
            f.block(0., 0., 0.071, 1.91, 0.39, 0.142, 0x36373a);
            f.block(0., 0., 0.149, 1.84, 0.336, 0.014, 0x15181b);
            f.panel(key, 0., 0., 0.158, 1.8, 0.3, 0xffffff);
            if near {
                for s in [-1., 1.] {
                    f.block(0., 0.186 * s, 0.154, 1.91, 0.018, 0.024, 0x414446);
                    f.block(0.942 * s, 0., 0.154, 0.026, 0.354, 0.024, 0x414446);
                    f.block(0.58 * s, 0.196, 0.071, 0.16, 0.002, 0.098, metal);
                    for i in -3..=3 {
                        f.block(0.59 * s + 0.023 * i as f64, -0.195, 0.071, 0.012, 0.002, 0.073, 0x15181c);
                    }
                }
            }
            v3(1.91, 0.394, 0.166)
        }
    }
}
