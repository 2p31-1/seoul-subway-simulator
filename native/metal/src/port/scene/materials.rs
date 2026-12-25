//! src/scene/materials.ts. The table itself is `material::Surfaces`.
use crate::canvas::{Gradient, Pen, canvas_map, css, hex};
use crate::geom::{color, rgb, v2};
use crate::js;
use crate::material::{Blending, Mat, Material, Param, Program, Surfaces, WEB_LOOK, mat};
use crate::scene::concrete_weathering::cast_finish;
use crate::scene::geometry::random;
use crate::texture::Texture;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightMode {
    Day,
    Dusk,
    Night,
}
/// `lightingMode`: `choice` is None for 'real'. `time` is in milliseconds.
pub fn lighting_mode(choice: Option<LightMode>, time: f64) -> LightMode {
    if let Some(choice) = choice {
        return choice;
    }
    let local = time + 32400000.;
    let minutes = (local / 60000.).floor().rem_euclid(1440.);
    let hour = (minutes / 60.).floor() + minutes % 60. / 60.;
    let k = js::cos((month(local) as f64 - 0.12) * js::PI / 6.);
    let (dawn, dusk) = (5.4 + 1.15 * k, 17.6 - 1.11 * k);
    if hour < dawn - 0.55 || hour > dusk + 0.58 {
        LightMode::Night
    } else if hour < dawn + 0.52 || hour > dusk - 0.64 {
        LightMode::Dusk
    } else {
        LightMode::Day
    }
}
/// `getUTCMonth()` of a time in milliseconds.
fn month(ms: f64) -> i64 {
    let days = (ms / 86400000.).floor() as i64 + 719468;
    let of_era = days.rem_euclid(146097);
    let year = (of_era - of_era / 1460 + of_era / 36524 - of_era / 146096) / 365;
    let day = of_era - (365 * year + year / 4 - year / 100);
    // Months counted from March.
    let shifted = (5 * day + 2) / 153;
    (shifted + 2) % 12
}

/// Metres one tile of the photographs covers.
pub mod tile {
    pub const CEMENT: f64 = 1.82;
    pub const LINER: f64 = 2.1;
    pub const BED: f64 = 2.5;
    pub const STONE: f64 = 1.7;
    pub const GRANITE: f64 = 1.8;
    pub const TILE: f64 = 1.27;
    pub const PORCELAIN: f64 = 1.9;
    pub const GRIME: f64 = 2.;
}
const PHOTOGRAPHS: [(&str, &str); 8] = [
    ("cement", "concrete_wall_009"),
    ("liner", "concrete_slab_wall_02"),
    ("bed", "concrete_floor_03"),
    ("stone", "gravel_floor"),
    ("granite", "granite_tile_03"),
    ("tile", "long_white_tiles"),
    ("porcelain", "interior_tiles"),
    ("grime", "metal_plate_02"),
];

fn shadow(c: &Pen, w: f64, h: f64) {
    let gr = Gradient::radial(w / 2., h / 2., 0., w / 2., h / 2., w / 2.)
        .stop(0., css("#fff"))
        .stop(0.44, css("#ffffffdc"))
        .stop(0.8, css("#ffffff27"))
        .stop(1., css("#ffffff00"));
    c.set_fill_style(gr);
    c.fill_rect(0., 0., w, h);
}
fn reflection(c: &Pen, w: f64, h: f64) {
    let gr = Gradient::linear(0., 0., w, 0.)
        .stop(0., css("#ffffff00"))
        .stop(0.48, css("#ffffffae"))
        .stop(0.52, css("#ffffffae"))
        .stop(1., css("#ffffff00"));
    c.set_fill_style(gr);
    c.fill_rect(0., 0., w, h);
}
/// Glazed tiles, .17 m by .23 m, laid in a plain grid with dark joints.
/// Four by three fill the .69 m sheet. Vertex colours carry the glaze.
fn square_tiles(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#6d6a64"));
    c.fill_rect(0., 0., w, h);
    let rng = random(77.);
    for i in js::range(0., 4.) {
        for j in js::range(0., 3.) {
            let v = 236 + (rng.next() * 18.) as u32;
            c.set_fill_style(hex(v * 0x01_01_01));
            c.fill_rect(i * w / 4. + 2.5, j * h / 3. + 2.5, w / 4. - 5., h / 3. - 5.);
        }
    }
}
fn dangsan_floor(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#5c584e"));
    c.fill_rect(0., 0., w, h);
    let stone = ["#b4afa8", "#aba8a2", "#b1ada7", "#a8a6a1"];
    for i in 0..4 {
        for j in 0..4 {
            let (x, y) = (i as f64 * 64., j as f64 * 64.);
            c.set_fill_style(css("#77736f"));
            c.fill_rect(x, y, 20., 20.);
            c.set_fill_style(css(stone[(i + 2 * j) % 4]));
            c.fill_rect(x + 21., y, 42., 20.);
            c.set_fill_style(css(stone[(2 * i + j + 1) % 4]));
            c.fill_rect(x, y + 21., 20., 42.);
            c.set_fill_style(css(stone[(i + j + 2) % 4]));
            c.fill_rect(x + 21., y + 21., 42., 42.);
        }
    }
}
/// Ochre, not lemon: in platform photographs of 19 lines the blue of these
/// blocks is about half their red and the green four fifths.
fn draw_tactile(c: &Pen, w: f64, h: f64, bump: bool) {
    tactile_in(c, w, h, bump, ["#d9b069", "#95774a", "#66502a", "#ecc67c", "#e6bf74"]);
}
/// Colours of the ground, the joint, the shade under a stud, the stud and its edge.
fn tactile_in(c: &Pen, w: f64, h: f64, bump: bool, [ground, joint, shade, stud, edge]: [&str; 5]) {
    c.set_fill_style(css(ground));
    c.fill_rect(0., 0., w, h);
    let rng = random(4771.);
    for _ in 0..7000 {
        c.set_fill_style(if rng.next() > 0.5 { css("#fff2") } else { css("#2222") });
        let (x, y) = (rng.next() * w, rng.next() * h);
        c.fill_rect(x, y, 1.5, 1.5);
    }
    c.set_stroke_style(css(joint));
    c.set_line_width(3.);
    c.stroke_rect(0., 0., w, h);
    let (across, down) = if bump { (5, 5) } else { (4, 1) };
    for i in 0..across {
        for j in 0..down {
            let x = w / across as f64 * (i as f64 + 0.5);
            let y = if bump { h / 5. * (j as f64 + 0.5) } else { h / 2. };
            c.begin_path();
            if bump {
                c.arc(x, y, 12., 0., js::PI * 2.);
            } else {
                c.round_rect(x - 10., 9., 20., h - 18., 6.);
            }
            c.set_shadow(0., 4., 3., css(shade));
            c.set_fill_style(css(stud));
            c.fill();
            c.set_shadow(0., 0., 0., css(shade));
            c.set_stroke_style(css(edge));
            c.set_line_width(1.);
            c.stroke();
        }
    }
}
fn tactile(bump: bool) -> Texture {
    canvas_map(256., 256., |c, w, h| draw_tactile(c, w, h, bump))
    .repeating()
}

struct Facades(Arc<Texture>);
impl Surfaces {
    /// `kit.facades`, the sheet of building fronts.
    pub fn facades(&self) -> Arc<Texture> {
        let sheet = self.memo.get(|| {
            let mut t = Texture::file("art/facades.png");
            t.srgb = true;
            t.anisotropy = 8.;
            Facades(Arc::new(t))
        });
        sheet.0.clone()
    }
    /// The constructor and `load` of the web. Pictures are named here and
    /// read by the renderer.
    pub fn open() -> Arc<Self> {
        let kit = Self::default();
        let standard = |roughness, metalness| Material { roughness, metalness, ..Material::standard() };
        let basic = |r, g, b| Material { color: rgb(r, g, b), ..Material::basic() };
        kit.set("base", standard(0.64, 0.08));
        kit.set("rubber", standard(0.91, 0.));
        kit.set("paint", standard(0.26, 0.19));
        kit.set("steel", standard(0.33, 0.76));
        kit.set("chrome", standard(0.16, 0.91));
        kit.set(
            "glass",
            Material { color: color(0xbddeea), transparent: true, opacity: 0.185, depth_write: false, ..standard(0.12, 0.4) },
        );
        // Screen doors. Seen from a lit platform the panes are dark and carry its
        // image. Depth is written so that the image is found on the pane itself.
        kit.set(
            "screen-glass",
            Material { color: color(0x6d787c), transparent: true, opacity: 0.27, ..standard(0.07, 0.1) },
        );
        // The platform side of the panes at a covered station. In photographs they
        // are nearly black and hide most of the track. The track side stays clear,
        // because films from the cab show the platform bright behind them.
        kit.set(
            "dark-glass",
            Material { color: color(0x20282b), transparent: true, opacity: 0.76, ..standard(0.07, 0.1) },
        );
        kit.set("post-enamel", standard(0.24, 0.04));
        kit.set("door-head", standard(0.3, 0.06));
        kit.set("light", Material::basic());
        kit.set("dim", basic(0.48, 0.48, 0.48));
        kit.set("gloom", Material { color: color(0x020509), ..Material::basic() });
        kit.set("red", basic(2.8, 0.065, 0.02));
        kit.set("lamp", basic(3.6, 3.56, 3.39));
        kit.set("strip", basic(1.44, 1.5, 1.54));
        kit.set(
            "shadow",
            Material {
                transparent: true,
                opacity: 0.72,
                depth_write: false,
                color: color(0x050708),
                map: Some(Arc::new(canvas_map(128., 128., shadow))),
                ..Material::basic()
            },
        );
        kit.set(
            "reflection",
            Material {
                transparent: true,
                opacity: 0.1,
                depth_write: false,
                blending: Blending::Additive,
                map: Some(Arc::new(canvas_map(128., 128., reflection))),
                ..Material::basic()
            },
        );
        for bump in [true, false] {
            let texture = Some(Arc::new(tactile(bump)));
            let name = if bump { "bumps" } else { "ribs" };
            kit.set(name, Material { map: texture.clone(), bump_map: texture, bump_scale: 0.04, ..standard(0.49, 0.) });
            if !WEB_LOOK {
                let open = if bump { "bumps-open" } else { "ribs-open" };
                kit.set(open, kit.material(mat(name)).plain_copy());
                let pale = ["#dfb06c", "#a98350", "#77552c", "#f0c684", "#ecbf7a"];
                let texture = Some(Arc::new(canvas_map(256., 256., |c, w, h| tactile_in(c, w, h, bump, pale)).repeating()));
                let name = if bump { "bumps-ochre" } else { "ribs-ochre" };
                kit.set(name, Material { map: texture.clone(), bump_map: texture, bump_scale: 0.04, ..standard(0.42, 0.) });
            }
        }
        let paving = Some(Arc::new(canvas_map(256., 256., dangsan_floor).repeating()));
        kit.set(
            "dangsan-skylight",
            Material { transparent: true, opacity: 0.63, depth_write: false, ..standard(0.46, 0.) },
        );
        kit.set(
            "dangsan-floor",
            Material { map: paving.clone(), bump_map: paving, bump_scale: 0.008, ..standard(0.43, 0.) },
        );
        let grid = Some(Arc::new(canvas_map(256., 256., square_tiles).repeating()));
        kit.set("square-tile", Material { map: grid, ..standard(0.32, 0.) });
        for (key, name) in PHOTOGRAPHS {
            let photo = |kind: &str| {
                let mut t = Texture::file(&format!("materials/{name}_{kind}.jpg")).repeating();
                t.anisotropy = if kind == "Diffuse" { 8. } else { 4. };
                t.srgb = kind == "Diffuse";
                Some(Arc::new(t))
            };
            let glossy = matches!(key, "granite" | "tile" | "porcelain");
            let scale = if glossy {
                0.48
            } else if key == "stone" {
                1.25
            } else {
                0.88
            };
            let roughness = if key == "granite" {
                0.47
            } else if glossy {
                0.55
            } else {
                0.94
            };
            let metalness = if key == "grime" {
                0.56
            } else if glossy {
                0.1
            } else {
                0.
            };
            kit.set(
                key,
                Material {
                    map: photo("Diffuse"),
                    normal_map: photo("nor_gl"),
                    roughness_map: photo("Rough"),
                    normal_scale: v2(scale, scale),
                    ..standard(roughness, metalness)
                },
            );
        }
        // Four posters on one sheet.
        let poster = || {
            let mut sheet = Texture::file("art/posters.png");
            sheet.srgb = true;
            sheet.anisotropy = 8.;
            sheet
        };
        for n in 0..4 {
            let mut t = poster();
            t.offset = v2((n % 2) as f64 * 0.5 + 0.002, (if n < 2 { 0.5 } else { 0. }) + 0.002);
            t.repeat = v2(0.496, 0.496);
            kit.set(&format!("ad{n}"), Material { map: Some(Arc::new(t)), ..basic(0.86, 0.86, 0.86) });
        }
        // The faces of instanced moulded parts are far smaller than one metre.
        // Sample in local object metres to avoid stretching a full concrete slab
        // over one clamp, sleeper or steel post.
        let patina = kit.material(Mat::BED).map.clone().unwrap();
        kit.set("sleeper", standard(0.92, 0.).with_program(Program("weathered-sleeper"), vec![("patina", (&patina).into())]));
        // Reuse the metal plate's surface detail, with the matte finish and
        // warm oxide of the web instead of the polished rail head's reflection.
        let plate = kit.material(Mat::GRIME);
        kit.set(
            "rail-web",
            Material {
                map: plate.map.clone(),
                normal_map: plate.normal_map.clone(),
                normal_scale: v2(0.42, 0.42),
                ..standard(0.82, 0.14)
            },
        );
        kit.edit(Mat::RAIL_WEB, true, |m| m.program = Some(Program("oxidised-rail")));
        kit.set("column", standard(0.83, 0.));
        cast_finish(&kit, Mat::SEOUL_PIER);
        cast_finish(&kit, Mat::CAST_PANEL);
        for (key, amount) in [
            (Mat::BASE, 0.25),
            (Mat::STEEL, 0.115),
            (Mat::RUBBER, 0.17),
            (Mat::PAINT, 0.085),
            (Mat::CHROME, 0.051),
            (Mat::COLUMN, 0.38),
        ] {
            kit.edit(key, false, |m| {
                m.program = Some(Program("built-surface-v1"));
                m.params = vec![("patina", (&patina).into()), ("amount", Param::Number(amount))];
            });
        }
        Arc::new(kit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::mat;
    use crate::oracle::{Value, check};

    #[test]
    fn same_as_web() {
        check("scene/materials", |case, input| match case {
            "table" => {
                let kit = Surfaces::open();
                let pair = |name: &Value| {
                    let key = mat(name.text());
                    Value::List(vec![(&*kit.material(key)).into(), (&*kit.vertex_material(key)).into()])
                };
                Value::List(input.list().iter().map(pair).collect())
            }
            "facades" => (&*Surfaces::open().facades()).into(),
            _ => Value::List(
                input
                    .nums()
                    .into_iter()
                    .map(|t| match lighting_mode(None, t) {
                        LightMode::Day => "day".into(),
                        LightMode::Dusk => "dusk".into(),
                        LightMode::Night => "night".into(),
                    })
                    .collect(),
            ),
        });
    }

    #[test]
    fn canvases_equal_the_web() {
        let web = seoul_canvas::trace::Web::run("materials");
        web.check("surfaces.0", shadow);
        web.check("surfaces.1", reflection);
        web.check("surfaces.2", |c, w, h| draw_tactile(c, w, h, true));
        web.check("surfaces.3", |c, w, h| draw_tactile(c, w, h, false));
    }
}
