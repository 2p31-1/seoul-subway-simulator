//! `src/scene/seoul-facades.ts`: the streamed blocks of Seoul, their painted
//! facades and the trees around them.
use super::geometry::{Batch, PI, Random, WHITE, random, tint};
#[path = "dangsan_walk.rs"]
mod dangsan_walk;
use dangsan_walk::dangsan_walk;
use super::avenue_trees;
use super::land::Land;
use super::materials::LightMode;
use super::seoul_landmarks::{
    Hotel, Rural, Tower, dragon_city, hotel_trim, ichon_estate, office_crown, pavement, ridge_roof, rural_roof, tower_type,
    yeoncheon_form, ESTATES,
};
use super::shop_map::shops_at;
use super::shopfronts::{Shopfronts, shop_layout};
use super::stations::gyeongin_halls::gyeongin_hall_row;
use super::stations::hall_stands::plain_halls;
use super::stations::town::named_building;
use super::storefronts::{Storefronts, storefront_site};
use super::sunk_beside::in_ramp;
use super::subway_entrances::at_entrance;
use crate::canvas::{Align, Font, Gradient, Ink, Pen, Picture, Stack, css, guarded};
use crate::course::Course;
use crate::geom::*;
use crate::operators;
use crate::js;
use crate::material::{Mat, Material, Program, Surfaces, WEB_LOOK, mat};
use crate::model::{Draw, Model};
use crate::texture::Texture;
use std::sync::{Arc, LazyLock};

/// The first six numbers retain the common footprint format. The remaining
/// fields are OSM building use, above-ground storeys, 동 number and offsets;
/// every one of them is 0 where the row of the web is shorter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeoulBlock {
    pub x: f64,
    pub z: f64,
    pub w: f64,
    pub l: f64,
    /// Thousandths of a radian.
    pub yaw: f64,
    pub h: f64,
    pub kind: f64,
    pub floors: f64,
    pub number: f64,
    pub outline: Option<Vec<f64>>,
}

// Seoul Institute, January 2015, https://data.si.re.kr/photo/05T00203Db3000
// and https://data.si.re.kr/photo/05T00204Db6000 . Adjust only estimated
// infill lots. The same record feeds the facade, road fitting and roof test.
pub fn dangsan_infill(b: &mut SeoulBlock) {
    let (w, l, h, kind, floors) = match (b.x, b.z) {
        (-6613., 3458.) => (19., 15., 33., 2., 8.),
        (-6626., 3471.) => (19., 15., 16., 0., 4.),
        (-6643., 3492.) => (15., 17., 15., 0., 4.),
        _ => return,
    };
    (b.w, b.l, b.yaw, b.h, b.kind, b.floors) = (w, l, 561., h, kind, floors);
}
#[derive(Clone, Copy, PartialEq)]
enum Front {
    Piers,
    Ribbon,
    Shops,
    Terminal,
}
fn station_front(x: f64, z: f64) -> Option<Front> {
    match (x, z) {
        (-6591., 3414.) | (-6613., 3458.) => Some(Front::Piers),
        (-6724., 3486.) | (-6697., 3450.) | (-6682., 3408.) => Some(Front::Ribbon),
        (-6626., 3471.) | (-6643., 3492.) => Some(Front::Shops),
        (10276., 3484.) => Some(Front::Terminal),
        _ => None,
    }
}

// Seoul Institute landscape archive. See seoul-facades.ts for photo IDs.
// The colour range describes a neighbourhood, not surveyed lots.
fn roof_district(x: f64, z: f64) -> Option<bool> {
    let within = |a: f64, b: f64, w: f64, h: f64| (x - a).abs() < w && (z - b).abs() < h;
    if within(6904., 2379., 250., 160.) || within(8063., 2839., 250., 150.) {
        Some(true) // Seongsu and Konkuk University also have blue metal roofs.
    } else if within(-5540., 8650., 400., 230.) || within(9563., 3202., 260., 180.)
        || within(7553., -10029., 320., 230.) || within(6165., -9678., 150., 290.)
    {
        Some(false)
    } else {
        None
    }
}
#[derive(Clone, Copy)]
struct Shaft {
    u: f64,
    v: f64,
    w: f64,
    l: f64,
    base: f64,
    levels: f64,
    techno: bool,
}
fn station_tower(x: f64, z: f64) -> Option<Shaft> {
    match (x, z) {
        (10410., 3366.) => Some(Shaft { u: -30., v: -40., w: 72., l: 26., base: 48., levels: 10., techno: true }),
        (6342., -9826.) => Some(Shaft { u: -36., v: 0., w: 44., l: 67., base: 39., levels: 9., techno: false }),
        _ => None,
    }
}
pub fn seoul_roof_height(row: &SeoulBlock, x: f64, z: f64) -> f64 {
    let Some(shaft) = station_tower(row.x, row.z) else { return seoul_building_height(row) };
    let (c, s) = (js::cos(row.yaw * 0.001), js::sin(row.yaw * 0.001));
    let u = (x - row.x) * c + (z - row.z) * s;
    let v = (z - row.z) * c - (x - row.x) * s;
    if (u - shaft.u).abs() <= shaft.w / 2. && (v - shaft.v).abs() <= shaft.l / 2. { row.h } else { shaft.base }
}
/// `Clearance::floor(x, z, w, l, angle)`: the roof of a railway below.
pub type Floor<'a> = &'a dyn Fn(f64, f64, f64, f64, f64) -> f64;
/// `traffic.park(batch, x, y, z, yaw, color, suv)`.
pub type Park<'a> = &'a dyn Fn(&Batch, f64, f64, f64, f64, u32, bool);

/// `Math.imul(a,k)^Math.imul(b,m)`
fn mix(a: f64, k: i32, b: f64, m: i32) -> i32 {
    js::imul(js::to_int32(a), k) ^ js::imul(js::to_int32(b), m)
}
fn block_random(row: &SeoulBlock) -> Random {
    random(mix(row.x, 7819, row.z, 46187) as f64)
}
pub fn seoul_building_height(row: &SeoulBlock) -> f64 {
    height_with(row, &block_random(row), yeoncheon_form(row))
}
fn height_with(row: &SeoulBlock, rng: &Random, rural: Option<Rural>) -> f64 {
    let SeoulBlock { w, l, h: known, kind, .. } = *row;
    if let Some(rural) = rural {
        return rural.height;
    }
    if js::truthy(known) {
        return known;
    }
    js::round(if kind == 3. { 8. + rng.next() * 4. } else { js::min(38., 4. + rng.next() * (w * l).sqrt() * 0.54) })
}

const BALCONY: f64 = 0.;
const STAIRS: f64 = 1.;
const GLASS: f64 = 2.;
const BRICK: f64 = 3.;
const SHOPS: f64 = 4.;
const STORAGE: f64 = 5.;
const END: f64 = 6.;
const LABELS: f64 = 7.;
const BRONZE: f64 = 8.;
const BLUE_GLASS: f64 = 9.;
const TILED: f64 = 10.;
/// Style, colour and gain of a cladding. Offices seen from the Line 2 viaduct
/// between Yongdap, Seongsu and Ttukseom are a mix of tiled walls with punched
/// windows, ribbon windows, pale or dark glass and brick. The shares and tones
/// are estimates from those views, and a building without its own survey takes
/// one of them by its map position.
const OFFICES: [(f64, u32, f64); 12] = [
    (TILED, 0xf1f1ec, 1.),
    (TILED, 0xd9d9d4, 1.),
    (TILED, 0xe6ddcc, 1.),
    (TILED, 0xb4b6b7, 1.),
    (SHOPS, 0xf2f2ee, 1.08),
    (SHOPS, 0xd5d2c8, 1.),
    (SHOPS, 0xb9c2c6, 1.),
    (GLASS, 0xd3ecfa, 3.6),
    (GLASS, 0xc6e4de, 3.),
    (GLASS, 0xe7edf5, 1.),
    (GLASS, 0xd8d2c6, 2.),
    (BRICK, 0xf0e2d8, 1.),
];
const TOWERS: [usize; 8] = [7, 7, 8, 9, 10, 4, 1, 8];
const BLOCKS: [usize; 10] = [0, 1, 2, 3, 0, 4, 5, 2, 11, 11];
const HOUSES: [usize; 5] = [0, 1, 2, 3, 2];
/// Seen by the camera that draws the river's reflection (layer 6).
pub const MIRROR_LAYER: u32 = 1 << 6;
pub const FOLIAGE: Mat = mat("Seoul foliage");
pub const BARK: Mat = mat("Seoul bark");
const CONTACT: Mat = mat("Seoul contact");

/// Apart from the unit box of `Batch`, as on the web: a draw of its own.
static AWNING: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
pub static CROWNS: LazyLock<[Arc<Geometry>; 4]> = LazyLock::new(|| [0, 1, 2, 3].map(|n| Arc::new(crown(n))));
/// A pair of bent, intersecting crowns per instance. Glazing the entire cutout
/// with one face normal made backlit leaves appear as solid black rectangles.
/// Use a cylindrical lighting gradient and baked occlusion at the base.
fn crown(n: usize) -> Geometry {
    let split = if n < 2 { 0.51 } else { 0.552 };
    let (left, right) = if n % 2 == 1 { (split, 1.) } else { (0., split) };
    // The trunk in each atlas cell is off-centre. Anchor both arms on the
    // actual root or a second, apparently levitating stem appears on slopes.
    let root_x = [0.263, 0.743, 0.315, 0.757][n];
    let (mut positions, mut colors, mut uv, mut indices, mut normals) = (vec![], vec![], vec![], vec![], vec![]);
    for arm in [false, true] {
        for v in [0., 0.42, 1.] {
            for u in [0., 0.5, 1.] {
                let a = (u - 0.5) * if arm { 0.89 } else { 1. };
                let b = js::pow(u - 0.5, 2.) * if arm { -0.42 } else { 0.42 };
                let offset = positions.len() / 3;
                positions.extend([if arm { b } else { a }, v * if arm { 0.96 } else { 1. }, if arm { a } else { b }]);
                let lum = (0.26 + 0.62 * v) * if arm { 0.95 } else { 1. };
                colors.extend([lum * 0.96, lum, lum * 0.91]);
                normals.extend([if arm { 0. } else { a }, 0.81, if arm { a } else { 0. }]);
                uv.push(if u == 0.5 {
                    root_x
                } else if u != 0. {
                    right
                } else {
                    left
                });
                uv.push(if n < 2 { 0.48 + v * if n == 1 { 0.377 } else { 0.52 } } else { v * 0.478 });
                if u != 0. && v != 0. {
                    indices.extend([offset - 4, offset - 3, offset, offset - 4, offset, offset - 1]);
                }
            }
        }
    }
    Geometry::from_lists(&indices, &positions, Some(&normals), Some(&uv), Some(&colors)).bound()
}
const FOLIAGE_COLORS: [u32; 5] = [0xe4ead5, 0xdee5bb, 0xb5d5bd, 0xe1d99b, 0xadd0ac];

/// The web defaults are `width = height` and `thicket = false`.
pub fn tree(b: &Batch, x: f64, y: f64, z: f64, height: f64, rng: &Random, width: f64, thicket: bool) {
    // Weeping willows are rare in the upland forest. Keep them more
    // frequent in low riverside thickets.
    let shape = (rng.next() * if y > 38. && thicket { 3.16 } else { 4. }).floor() as usize;
    // The bluish tones stay green all winter. Most trees do not, and no willow.
    let shade = match (rng.next() * 5.).floor() as usize {
        2 if !WEB_LOOK => 0xbcd5a6,
        4 if !WEB_LOOK && shape == 3 => 0xb4d09c,
        n => FOLIAGE_COLORS[n],
    };
    let [light, turn, girth] = std::array::from_fn(|_| rng.next());
    // The cards only stand for woods and bushes. Seen from a footway in
    // winter they are not a tree.
    if !thicket && height >= 2.5 && b.kit.has(avenue_trees::WOOD) {
        if !b.on_street(x, z, js::min(2.2, width * 0.18)) && !in_ramp(&b.course, x, z, 0.3) {
            let kind = avenue_trees::mixed(v3(x, y, z), matches!(shade, 0xb5d5bd | 0xadd0ac));
            let width = js::min(width, height * 0.95) * (0.86 + girth * 0.2);
            avenue_trees::stand(b, kind, v3(x, y, z), [width, height * 0.93, 0.92], [turn, light]);
        }
        return;
    }
    let shade = tint(shade, 0.39 + light * 0.47);
    let mut matrix = Matrix4::new();
    matrix.make_rotation_y(turn * PI);
    matrix.scale(v3(width * (0.86 + girth * 0.36), height, width));
    matrix.set_position(x, y - height * if thicket && height < 6. { 0.27 } else { 0.078 }, z);
    if b.on_street(x, z, js::min(2.2, width * 0.18)) || in_ramp(&b.course, x, z, 0.3) {
        return;
    }
    b.add(&CROWNS[shape], FOLIAGE, &matrix, shade);
    if !thicket && height > 4.3 && b.kit.has(BARK) {
        let trunk = v3(x, y + height * 0.29, z);
        let scale = js::min(height * 0.016, 0.167);
        b.rod(BARK, v3(x, y - 0.61, z), trunk, scale, 0x574b3f, 0.);
        for sign in [-1., 1.] {
            let arm = v3(x + sign * width * 0.124, y + height * 0.443, z + sign * width * 0.071);
            b.rod(BARK, trunk, arm, scale * 0.48, 0x63564a, 0.);
        }
    }
}

/// A shrub or small tree in an indoor bed. Streets overhead do not matter.
pub fn potted(b: &Batch, at: Vector3, height: f64, rng: &Random, width: f64) {
    if !b.kit.has(FOLIAGE) {
        return;
    }
    let shape = (rng.next() * 3.).floor() as usize;
    // Indoors the leaves stay on all year: only the evergreen tones.
    let shade = match (rng.next() * 5.).floor() as usize {
        n if WEB_LOOK => FOLIAGE_COLORS[n],
        n => FOLIAGE_COLORS[if n % 2 == 0 { 2 } else { 4 }],
    };
    let shade = tint(shade, 1.5 + rng.next() * 0.7);
    let mut matrix = Matrix4::new();
    matrix.make_rotation_y(rng.next() * PI);
    matrix.scale(v3(width, height, width));
    matrix.set_position(at.x, at.y - height * 0.2, at.z);
    b.add(&CROWNS[shape], FOLIAGE, &matrix, shade);
}

/// Adds the foliage and bark of the Seoul lines to the surfaces.
pub fn load_seoul_trees(kit: &Surfaces) {
    let mut texture = Texture::file("art/riverside-trees.png");
    texture.srgb = true;
    texture.anisotropy = 4.;
    let canopy =
        Material { map: Some(Arc::new(texture)), vertex_colors: true, alpha_test: 0.31, roughness: 1., ..Material::standard() };
    kit.set("Seoul foliage", canopy.with_program(Program("seoul-canopy"), vec![("season", vec![0.; 4].into())]));
    kit.set("Seoul bark", Material::standard());
    super::avenue_trees::load(kit);
    super::season::load(kit);
}

const SEOUL: Stack = &["Seoul", "sans-serif"];
/// Bake grain into the colour atlas once, with no additional GPU texture.
fn render_grain() -> Picture {
    let rng = random(725.);
    let mut pixels = Vec::with_capacity(64 * 64 * 4);
    for _ in 0..64 * 64 {
        let v = if rng.next() < 0.6 { 34 } else { 255 };
        // Stored like `Uint8ClampedArray`, which rounds halves to even.
        pixels.extend([v, v, v, (rng.next() * 13.).round_ties_even() as u8]);
    }
    let tile = Pen::new(64., 64.);
    tile.write_pixels(&pixels, 0, 0, 64);
    tile.image()
}

/// The colour atlas and its light, kept with the surfaces.
struct Sheets {
    albedo: Arc<Texture>,
    emission: Arc<Texture>,
}
fn sheets(kit: &Surfaces) -> Arc<Sheets> {
    kit.memo.get(|| {
        let (wall, light) = (Pen::new(2048., 1024.), Pen::new(2048., 1024.));
        guarded(|| paint(&wall, &light));
        let share = |pen: Pen| {
            let mut t = Texture::canvas(pen.finish());
            t.srgb = true;
            t.anisotropy = 8.;
            Arc::new(t)
        };
        Sheets { albedo: share(wall), emission: share(light) }
    })
}
/// Two matching sheets. Curtains, blinds, lighting and mullions are painted
/// together so light can never spill across a parapet. Modules are four bays
/// wide and eight storeys tall. Ichon-ro reference (apartment access side)
/// https://map.kakao.com/link/roadview/37.524373,126.956611
fn paint(wall: &Pen, light: &Pen) {
    let rng = random(17186.);
    let grain = render_grain();
    light.set_fill_style(css("#000"));
    light.fill_rect(0., 0., 2048., 1024.);
    for style in 0..=6usize {
        for row in 0..8 {
            for col in 0..4 {
                let x = ((style % 4) * 512 + col * 128) as f64;
                let y = if style < 4 { 512 + row * 64 } else { row * 64 } as f64;
                paint_bay(wall, light, &grain, &rng, style, x, y);
            }
        }
    }
    wall.set_fill_style(css("#eaedea"));
    wall.fill_rect(1536., 0., 512., 512.);
    wall.set_font(Font::new(&["sans-serif"], 700, 104.));
    wall.set_text_align(Align::Center);
    wall.set_fill_style(css("#384650"));
    for i in 0..10 {
        wall.fill_text(&i.to_string(), (1600 + (i % 4) * 128) as f64, (100 + i / 4 * 128) as f64, None);
    }
    // The two unused digit cells hold estate names for Ichon-dong.
    for (i, label) in ESTATES.into_iter().enumerate() {
        let (x, y) = ((1856 + (i % 2) * 128) as f64, (256 + i / 2 * 64) as f64);
        wall.set_fill_style([css("#224369"), css("#286455"), css("#395f8a"), css("#376b57")][i]);
        wall.fill_rect(x - 54., y + 7., 108., 5.);
        wall.set_font(Font::new(SEOUL, 700, 27.));
        wall.fill_text(operators::sign(label).0[0], x, y + 46., 107.);
    }
    // The last row of the number sheet holds the illuminated fascia
    // panels. Generic shop types only, no invented business names.
    let names = ["약 국", "부동산", "세 탁", "카 페", "문 구", "식 당", "편 의 점", "안 경"];
    let inks = [css("#277252"), css("#b83a29"), css("#26528b"), css("#453830"), css("#334352"), css("#ae532d"), css("#31707f"), css("#464b55")];
    for (i, title) in names.into_iter().enumerate() {
        let (x, y) = ((1536 + i % 2 * 256) as f64, (384 + i / 2 * 32) as f64);
        for (ctx, back, ink) in [(wall, inks[i], css("#fffcf0")), (light, css("#080b0e"), css("#d9dfd3"))] {
            ctx.set_fill_style(back);
            ctx.fill_rect(x, y, 256., 32.);
            ctx.set_font(Font::new(SEOUL, 700, 23.));
            ctx.set_text_align(Align::Center);
            ctx.set_fill_style(ink);
            ctx.fill_text(title, x + 128., y + 24., None);
        }
    }
}
/// One bay of one storey, 128 by 64 pixels.
fn paint_bay(wall: &Pen, light: &Pen, grain: &Picture, rng: &Random, style: usize, x: f64, y: f64) {
    let (glass, shops, storage, stairs) = (style == 2, style == 4, style == 5, style == 1);
    let fill = |a: f64, b: f64, w: f64, h: f64, color: Ink| {
        wall.set_fill_style(color);
        wall.fill_rect(x + a, y + b, w, h);
    };
    let pane = |a: f64, b: f64, w: f64, h: f64, n: usize| {
        let office = glass || shops;
        let chance = if shops {
            0.65
        } else if office {
            0.29
        } else if stairs {
            0.32
        } else {
            0.38
        };
        let lit = rng.next() < chance;
        let tones: &[Ink] = if office {
            &[css("#fcc687"), css("#ddf3ff"), css("#f1faff"), css("#c8eafe")]
        } else {
            &[css("#f8be7e"), css("#eefcff"), css("#ffdb9c"), css("#ffd89c"), css("#f0ddc0")]
        };
        let color = tones[(rng.next() * if office { 4. } else { 5. }).floor() as usize];
        let blinds = if rng.next() < if office { 0.36 } else { 0.24 } { (rng.next() * h * 0.9).floor() } else { 0. };
        let curtain = if !office && blinds == 0. && !storage && rng.next() < 0.59 { (0.1 + rng.next() * 0.36) * w } else { 0. };
        let fabric = [css("#efe4d3bf"), css("#ccd6dfee"), css("#bfb8abdc"), css("#aba29ddd")][(rng.next() * 4.).floor() as usize];
        let scene = 0.32 + rng.next() * 0.35;
        let brightness = 0.32 + rng.next() * 0.55;
        let frame = js::max(0., a - 1.);
        fill(frame, b - 2., js::min(128., a + w + 1.) - frame, h + 4., css("#73767a"));
        fill(a, b - 1., w, h + 2., if office { css("#324550") } else { css("#dee1df") });
        let parts = n as f64;
        for j in 0..n {
            let j = j as f64;
            let (left, top, s, t) = (x + a + j * w / parts + 1., y + b + 1., w / parts - 2., h - 2.);
            let mut window = Gradient::linear(left, top, left, top + t);
            window.add_color_stop(0., if office { css("#3c5869") } else { css("#485459") });
            window.add_color_stop(scene - 0.14, if office { css("#91b4be") } else { css("#8297a0") });
            window.add_color_stop(scene, if office { css("#415f69") } else { css("#44585c") });
            window.add_color_stop(1., if office { css("#203a4a") } else { css("#354751") });
            wall.set_fill_style(&window);
            wall.fill_rect(left, top, s, t);
            wall.set_fill_style(if rng.next() > 0.5 { css("#14253642") } else { css("#d8e9ff2a") });
            wall.fill_rect(left, top, s, t);
            if lit {
                let mut glow = Gradient::linear(left, top, left, top + t);
                glow.add_color_stop(0., color);
                glow.add_color_stop(0.46, color.alpha(197. / 255.));
                glow.add_color_stop(1., color.alpha(87. / 255.));
                light.set_global_alpha(brightness * (0.83 + rng.next() * 0.17));
                light.set_fill_style(&glow);
                light.fill_rect(left, top, s, t);
                light.set_global_alpha(1.);
                if office && blinds < 6. {
                    light.set_fill_style(css("#e5f7ff"));
                    light.fill_rect(left + 2., top + 6., s - 4., 2.);
                }
            }
            let cover = |u: f64, v: f64, width: f64, height: f64, ink: Ink, shade: Ink| {
                wall.set_fill_style(ink);
                wall.fill_rect(left + u, top + v, width, height);
                if lit {
                    light.set_fill_style(shade);
                    light.fill_rect(left + u, top + v, width, height);
                }
            };
            if office || rng.next() < 0.43 {
                let shelf = 1. + rng.next() * t * 0.32;
                cover(0., t - shelf, s, shelf, css("#16212365"), css("#0e0903a0"));
                cover(s * 0.12, t - shelf - 2., s * 0.44, 2., css("#15212a68"), css("#0006"));
            }
            if blinds != 0. {
                cover(0., 0., s, blinds, fabric, css("#0009"));
                let mut i = 2.;
                while i < blinds {
                    cover(0., i, s, 1., css("#493d324c"), css("#0006"));
                    i += 3.;
                }
                cover(0., blinds, s, 1., css("#343d49a0"), css("#000b"));
            } else if curtain != 0. {
                // Keep folds continuous across the sash, leaving the frame dark.
                for side in [-1., 1.] {
                    let width = js::min(s, curtain - if side < 0. { j } else { parts - 1. - j } * w / parts);
                    if width <= 0. {
                        continue;
                    }
                    let start = if side < 0. { 0. } else { s - width };
                    cover(start, 0., width, t, fabric, css("#0006"));
                    let mut i = 1.;
                    while i < width - 1. {
                        cover(start + i, 0., 1.3, t, css("#40383846"), css("#0006"));
                        i += 4.;
                    }
                }
            }
            cover(0., 0., s, 1.5, css("#14212e81"), css("#0006"));
            wall.set_fill_style(css("#e1f5ff57"));
            wall.fill_rect(left, top + 2., 1., t - 2.);
        }
    };
    fill(0., 0., 128., 64., [css("#ebebe5"), css("#e7e6df"), css("#4a646f"), css("#b58874"), css("#bcc1bf"), css("#c2c8c7"), css("#eaedea")][style]);
    if matches!(style, 0 | 1 | 6) {
        wall.set_fill_style(grain);
        wall.fill_rect(x, y, 128., 64.);
        let mut wash = Gradient::linear(x, y, x, y + 64.);
        wash.add_color_stop(0., css("#2625231a"));
        wash.add_color_stop(0.35, css("#524b4000"));
        wash.add_color_stop(1., css("#fff8ed24"));
        wall.set_fill_style(&wash);
        wall.fill_rect(x, y, 128., 64.);
        for _ in 0..10 {
            let a = (rng.next() * 122.).floor();
            let w = 1. + rng.next() * 5.;
            fill(a, 2., w, 4. + 27. * rng.next(), css("#5148390b"));
        }
    }
    fill(0., 0., 128., 3., css("#2d323835"));
    fill(0., 3., 128., 4., css("#24253010"));
    match style {
        // balcony
        0 => {
            pane(2., 6., 70., 46., 3);
            pane(74., 6., 52., 46., 3);
            light.set_fill_style(css("#000"));
            for i in 0..20 {
                let i = i as f64;
                fill(2. + i * 6.3, 37., 1., 17., css("#a3acad"));
                light.fill_rect(x + 2. + i * 6.3, y + 37., 1., 17.);
            }
            light.fill_rect(x, y + 36., 128., 2.);
            fill(0., 36., 128., 2., css("#c1c9ce"));
            fill(0., 53., 128., 3., css("#535f62"));
        }
        // stairs
        1 => {
            pane(3., 9., 33., 25., 2);
            pane(46., 9., 27., 25., 2);
            fill(82., 0., 38., 64., css("#919ea1"));
            fill(84., 0., 35., 64., css("#b7c8cd"));
            pane(87., 4., 29., 49., 2);
            fill(119., 0., 5., 64., css("#3a3b3c3d"));
            if rng.next() < 0.65 {
                fill(5., 41., 19., 14., css("#c3c8ca"));
                fill(7., 43., 10., 10., css("#727c80"));
                for k in 0..5 {
                    fill(7., 43. + 2. * k as f64, 10., 1., css("#acb4b6"));
                }
            }
        }
        // glass
        2 => {
            pane(0., 3., 64., 45., 3);
            pane(64., 3., 64., 45., 3);
            fill(0., 52., 128., 2., css("#adbac2"));
            fill(0., 62., 128., 2., css("#273843"));
        }
        // brick
        3 => {
            for j in 0..16 {
                for i in 0..9 {
                    let a = (16 * i - (j % 2) * 8) as f64;
                    if a < 128. {
                        let width = js::min(js::min(15., 128. - a), 15. + a);
                        fill(js::max(0., a), (j * 4) as f64, width, 3., if rng.next() < 0.4 { css("#29101138") } else { css("#ffc89e40") });
                    }
                }
            }
            pane(10., 11., 44., 30., 3);
            pane(70., 11., 44., 30., 3);
            fill(0., 58., 128., 4., css("#c6c3be"));
        }
        // shops
        4 => {
            pane(3., 7., 122., 44., 6);
            fill(0., 57., 128., 4., css("#545b5a"));
        }
        // storage
        5 => {
            for i in 0..21 {
                fill(6. * i as f64, 0., 2., 64., css("#5353532a"));
            }
            pane(7., 6., 114., 15., 8);
        }
        // end
        _ => {
            fill(0., 0., 128., 1., css("#9ea4a4"));
            fill(0., 1., 128., 1., css("#f4f4ef"));
        }
    }
}

const FACADES: [(Mat, &str); 3] = [
    (mat("Seoul buildings day"), "Seoul buildings day"),
    (mat("Seoul buildings dusk"), "Seoul buildings dusk"),
    (mat("Seoul buildings night"), "Seoul buildings night"),
];
/// The key of the facade material for a light mode, made on first use.
pub fn seoul_facade(kit: &Surfaces, mode: LightMode) -> Mat {
    let (key, name) = FACADES[mode as usize];
    if kit.has(key) {
        return key;
    }
    let tex = sheets(kit);
    let day = mode == LightMode::Day;
    let material = Material {
        map: Some(tex.albedo.clone()),
        vertex_colors: true,
        roughness: 0.74,
        emissive_map: (!day).then(|| tex.emission.clone()),
        emissive: color(0xffffff),
        emissive_intensity: match mode {
            LightMode::Day => 0.,
            LightMode::Dusk => 0.67,
            LightMode::Night => 1.72,
        },
        ..Material::standard()
    };
    let program = Program(if day { "seoul-blocks-day-v5" } else { "seoul-blocks-lit-v5" });
    kit.set(name, material.with_program(program, vec![]))
}
/// Darkening where a wall meets the ground.
fn contact_material(kit: &Surfaces) -> Mat {
    if !kit.has(CONTACT) {
        let m = Material { vertex_colors: true, transparent: true, depth_write: false, ..Material::basic() };
        kit.set("Seoul contact", Material { polygon_offset: Some([-1., -1.]), ..m });
    }
    CONTACT
}

/// Suppress simplified OSM boxes overlapping the full Yongsan station model.
pub struct Footprint {
    cx: f64,
    cz: f64,
    dx: f64,
    dz: f64,
}
pub fn station_footprint(c: &Course) -> Option<Footprint> {
    let station = c.stations.iter().find(|s| s.stop.name == "용산")?;
    let p = c.frame(station.d);
    let offset = if c.line.code.starts_with("Kc") { 49. } else { 17. } * c.dir;
    Some(Footprint { cx: p.x - p.dz * offset, cz: p.z + p.dx * offset, dx: p.dx, dz: p.dz })
}
impl Footprint {
    pub fn covers(&self, x: f64, z: f64, w: f64, l: f64, yaw: f64) -> bool {
        let p = self;
        let (dx, dz) = (x - p.cx, z - p.cz);
        if dx.abs() > 320. || dz.abs() > 320. {
            return false;
        }
        let (cs, sn) = (js::cos(yaw), js::sin(yaw));
        let (a, b) = ((p.dz * cs - p.dx * sn).abs(), (p.dx * cs + p.dz * sn).abs());
        let overlaps = |across: f64, along: f64| {
            (dx * p.dz - dz * p.dx).abs() < across + (w * a + l * b) / 2.
                && (dx * p.dx + dz * p.dz).abs() < along + (w * b + l * a) / 2.
                && (dx * cs + dz * sn).abs() < w / 2. + across * a + along * b
                && (dx * sn - dz * cs).abs() < l / 2. + across * b + along * a
        };
        // Keep the narrower 14-track approaches clear past the concourse.
        overlaps(110., 123.) || overlaps(64., 215.)
    }
}

/// Centres of OSM train_station footprints replaced by purpose-built Kh
/// models. Check both coordinates so neighbouring shops stay in the scene.
#[rustfmt::skip]
const GYEONGGANG_HALLS: [(f64, f64); 8] = [
    (19917., 17469.), (24328., 18555.), (32552., 23914.), (37770., 27806.),
    (41055., 33456.), (45287., 33973.), (52394., 30202.), (57521., 31471.),
];
/// Jabeolle and pool facilities.
const JABEOLLE: [(f64, f64); 5] = [(7738., 3922.), (7933., 3995.), (7976., 4008.), (7986., 4038.), (7960., 4058.)];
/// The platform scene builds the Namwirye station building.
const NAMWIRYE: (f64, f64) = (14263., 11428.);
/// The platform scene builds Jangam's hall and the depot workshops.
const JANGAM: [(f64, f64); 4] = [(6680., -14887.), (6563., -14892.), (6583., -15055.), (6528., -14923.)];

/// The platform scene builds the iris garden's visitor centre and the
/// Line 1 concourse at Dobongsan.
/// The hall of Daebang and the station buildings of Incheon, Gwangundae,
/// Seodongtan, Seryu and Sinchang beside the tracks, the bus deck of Songnae,
/// the store beside Anyang, and the hall and the Line 7 shed at Dobongsan.
/// Three filled-in houses, on no map, stood on the open square north of
/// Dongincheon (#28230, #28231).
const K1_FRONTS: [(f64, f64); 13] = [
    (-4606., 5882.),
    (-31914., 10005.),
    (7375., -6394.),
    (6553., 41075.),
    (3192., 35712.),
    (-2454., 88391.),
    (-19839., 8664.),
    (-4930., 18145.),
    (6057., -13707.),
    (6032., -13634.),
    (-30447., 10057.),
    (-30420., 10055.),
    (-30432., 10081.),
];
/// Rotunda, canopy and both blocks of the mall in front of Yongsan, and six
/// filled-in houses that are on no map and stood on its open square.
const YONGSAN: [(f64, f64); 10] = [
    (-1112., 4077.),
    (-1124., 4106.),
    (-1071., 4033.),
    (-1179., 4124.),
    (-1070., 4072.),
    (-1097., 4105.),
    (-1108., 4117.),
    (-1052., 4066.),
    (-1084., 4090.),
    (-1168., 4153.),
];
const DOBONGSAN: [(f64, f64); 2] = [(6117., -13712.), (6032., -13634.)];

/// One quad of a facade: bottom edge, heights, sheet and its texture window.
struct Wall {
    a: [f64; 2],
    b: [f64; 2],
    y: f64,
    high: f64,
    style: f64,
    /// left, right, low, up
    uv: [f64; 4],
    shade: Color,
    bottom: f64,
}

/// The walls and flat roofs of a tile.
#[derive(Default)]
struct Facades {
    vertices: Vec<Vertex>,
    /// Which module of the atlas, for the shader.
    sheet: Vec<f32>,
    indices: Vec<u32>,
}
impl Facades {
    fn next(&self) -> u32 {
        self.vertices.len() as u32
    }
    fn point(&mut self, x: f64, z: f64, y: f64, u: f64, v: f64, sheet: f64, c: Color, f: f64) {
        self.vertices.push(Vertex::at([x, y, z], [u, v]).with_color([c.r * f, c.g * f, c.b * f]));
        self.sheet.push(sheet as f32);
    }
    fn wall(&mut self, w: Wall) {
        let k = self.next();
        let Wall { a: [ax, az], b: [bx, bz], y, high, style, uv: [left, right, low, up], shade, bottom } = w;
        self.point(ax, az, y, left, low, style, shade, bottom);
        self.point(bx, bz, y, right, low, style, shade, bottom);
        self.point(ax, az, high, left, up, style, shade, 1.);
        self.point(bx, bz, high, right, up, style, shade, 1.);
        self.indices.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
    }
    fn draw(self, key: Mat) -> Draw {
        let has = Has { normal: true, uv: true, color: true };
        let extra = vec![Extra::f32("sheet", 1, self.sheet)];
        let shape = Geometry { vertices: self.vertices, indices: self.indices, has, extra, ..Geometry::default() };
        let mut draw = Draw::new(shape.compute_vertex_normals().bound(), key);
        (draw.cast_shadow, draw.receive_shadow) = (true, true);
        draw
    }
}
/// The soft dark strips along the foot of the walls.
#[derive(Default)]
struct Contact {
    vertices: Vec<Vertex>,
    /// `color` of the web has four parts here.
    rgba: Vec<f32>,
    indices: Vec<u32>,
}
impl Contact {
    /// Follow the actual triangulated ground at the edges of each footprint.
    fn edge(&mut self, land: &dyn Land, a: Vector2, b: Vector2, dx: f64, dz: f64, h: f64) {
        let distance = a.distance_to(b);
        let width = js::min(5.8, 1.1 + h * 0.083);
        let count = (distance / 9.).ceil();
        for j in 0..=count as usize {
            let x = a.x + distance * j as f64 / count * dx;
            let z = a.y + distance * j as f64 / count * dz;
            let k = self.vertices.len() as u32;
            for (x, z, alpha) in [
                (x, z, 0.63),
                (x - dz * width * 0.22, z + dx * width * 0.22, 0.32),
                (x - dz * width, z + dx * width, 0.),
            ] {
                self.vertices.push(Vertex::at([x, pavement(land, x, z) + 0.024, z], [0., 0.]));
                self.rgba.extend([0.012, 0.019, 0.026, alpha]);
            }
            if j > 0 {
                for n in [k, k + 1] {
                    self.indices.extend([n - 3, n - 2, n, n, n - 2, n + 1]);
                }
            }
        }
    }
    fn draw(self, key: Mat) -> Draw {
        let extra = vec![Extra::f32("color", 4, self.rgba)];
        Draw::new(Geometry { vertices: self.vertices, indices: self.indices, extra, ..Geometry::default() }.bound(), key)
    }
}

/// Draw a complete tile in one indexed mesh. No extra draw call per apartment,
/// projected stair core, window or 동 number. All points are in map metres.
pub struct SeoulBlocks {
    pub batch: Batch,
    station: Option<Footprint>,
    fronts: Option<Storefronts>,
    shops: Option<Shopfronts>,
    walls: Facades,
    contact: Contact,
    material: Mat,
}
impl SeoulBlocks {
    pub fn new(course: &Arc<Course>, kit: &Arc<Surfaces>, name: &'static str) -> Self {
        Self {
            batch: Batch::new(course, kit, name),
            station: station_footprint(course),
            fronts: None,
            shops: None,
            walls: Facades::default(),
            contact: Contact::default(),
            material: Mat::BASE,
        }
    }
    /// OSM 3396415965–70 and 953204654. Seoul Institute,
    /// https://data.si.re.kr/photo/05T00202Db2000 . The transverse axis
    /// points east regardless of train direction.
    pub fn dangsan_street(&self, land: &dyn Land) {
        let b = &self.batch;
        let point = |t: f64, s: f64, y: f64| v3(-6656. + 0.531 * t + 0.847 * s, y, 3456. - 0.847 * t + 0.531 * s);
        let slab = |key: Mat, t, s, y, w, h, l, tone: u32| {
            let p = point(t, s, y);
            b.block(key, p.x, y, p.z, w, h, l, tone, -js::atan2(0.531, 0.847));
        };
        let panel = |t, s, y, w, h, l, tone| slab(Mat::BASE, t, s, y, w, h, l, tone);
        let rng = random(237.);
        // Raised brick planters at exit 3, Seoul Metro 20200802230, page 2.
        for (t, s) in [(80., -24.), (89., -24.), (-11., 19.5), (9., 19.5), (-38., 19.5)] {
            let p = point(t, s, 0.);
            if b.on_street(p.x, p.z, 1.3) {
                continue;
            }
            let base = pavement(land, p.x, p.z);
            panel(t, s, base - 0.06, 1.74, 1.08, 4.52, 0x845e4e);
            panel(t, s, base + 0.48, 1.82, 0.11, 4.62, 0xad8370);
            panel(t, s, base + 0.53, 1.47, 0.08, 4.28, 0x504a35);
            tree(b, p.x, base + 0.48, p.z, 7.7 + rng.next() * 2.7, &rng, 6.2, false);
            for q in [-1.4, 1.4] {
                let a = point(t + q, s, 0.);
                tree(b, a.x, base + 0.55, a.z, 1.35, &rng, 1.74, true);
            }
        }
        if b.course.line.code != "K2" {
            return;
        }
        let Some(st) = b.course.stations.iter().find(|s| s.stop.code == "237") else { return };
        let rail = b.course.frame(st.d - 79. * b.course.dir).y;
        let (t, floor, ceiling, cream) = (-79., rail - 5.05, rail - 1.4, 0xcccac0);
        let level = |t, s| {
            let p = point(t, s, 0.);
            pavement(land, p.x, p.z)
        };
        for sign in [-1., 1.] {
            let s = if sign < 0. { -24.4 } else { 19.6 };
            let lift = t + 3.97;
            let p = point(lift, s, 0.);
            let (base, top) = (pavement(land, p.x, p.z) - 0.41, rail + 2.6);
            let (start, stop) = (-2. + sign * 9.18, s + sign * 6.);
            let (mid, width) = ((start + stop) / 2., (stop - start).abs());
            panel(t, mid, floor + 0.15, width, 0.3, 3.88, cream);
            panel(t, mid, ceiling - 0.14, width, 0.28, 3.88, cream);
            for side in [-1., 1.] {
                let edge = t + side * 1.81;
                let span = if side < 0. { width - 3.6 } else { width };
                let centre = start + sign * span / 2.;
                panel(edge, centre, floor + 0.67, span, 0.84, 0.22, cream);
                slab(Mat::STEEL, edge, centre, floor + 2.22, span, 2.27, 0.1, 0x617679);
                let bays = (span / 1.21).ceil();
                for j in 0..=bays as usize {
                    panel(edge, start + sign * span * j as f64 / bays, floor + 2.21, 0.12, 2.39, 0.21, cream);
                }
                b.rod(Mat::BASE, point(edge, start + sign * 2., ceiling), point(lift - 1.75, s + side * 1.73, top - 0.35), 0.1, cream, 0.);
            }
            panel(t, stop, floor + 1.83, 0.15, 3.6, 3.88, cream);
            let t = lift;
            slab(Mat::STEEL, t, s, (top + base) / 2., 4.04, top - base, 4.04, 0x516569);
            for u in [-1.96, 1.96] {
                for v in [-1.96, 1.96] {
                    panel(t + u, s + v, (top + base) / 2., 0.46, top - base, 0.46, cream);
                }
            }
            for h in [base + 0.68, (base + floor) * 0.5, floor, ceiling, top] {
                panel(t, s, h, 4.44, 0.43, 4.44, cream);
            }
            for side in [-1., 1.] {
                for u in [-1.63, 1.63] {
                    b.rod(Mat::BASE, point(t + side * 2.055, s + u, floor), point(t + side * 2.055, s - u, base + 0.68), 0.073, 0xa09f93, 0.);
                }
                panel(t + side * 2.04, s, (top + base) / 2., 0.092, top - base, 0.14, cream);
            }
            panel(t, s, top + 0.28, 4.68, 0.22, 4.68, 0x9e9e96);
            slab(Mat::STEEL, t - 2.08, s, base + 1.63, 1.88, 2.58, 0.14, 0xabb2b2);
            let (kerb, span) = if sign < 0. { (-20.65, 10.8) } else { (16.48, 8.91) };
            for i in 0..11 {
                let u = -94. + 2. * i as f64;
                for j in 0..5 {
                    let v = kerb + sign * span * (j as f64 + 0.5) / 5.;
                    let tone = if (i + j) % 3 != 0 { 0xb5b5ae } else { 0xabaeaa };
                    slab(Mat::CEMENT, u, v, level(u, v) - 0.086, span / 5., 0.294, 2., tone);
                }
            }
            let v = kerb + sign * 1.86;
            let h = level(-86., v);
            let planted = point(-86., v, h);
            tree(b, planted.x, h, planted.z, 6.28, &rng, 4.57, false);
            for j in [-1., 1.] {
                for k in [-1., 1.] {
                    slab(Mat::STEEL, -86. + k * 0.83, v + j * 0.85, h + 0.27, 0.092, 0.54, 0.091, 0x879294);
                }
                for q in [-0.14, 0., 0.14] {
                    panel(-86., v + j * 0.85 + q, h + 0.55, 0.121, 0.085, 2.31, 0x765546);
                }
                panel(-86. + j * 0.99, v, h + 0.55, 1.25, 0.085, 0.39, 0x765546);
            }
            for i in 0..4 {
                let u = -92.9 + i as f64 * 1.12;
                let y = level(u, v);
                for j in [-1., 1.] {
                    slab(Mat::STEEL, u + j * 0.41, v, y + 0.47, 0.061, 0.896, 0.061, 0xa9b2b6);
                }
                slab(Mat::STEEL, u, v, y + 0.9, 0.061, 0.061, 0.87, 0xa9b2b6);
            }
        }
        dangsan_walk(b, land, rail);
        for (a, s, n) in [(256., 32., 10), (266., 50., 10), (282., 6., 6), (266., -16., 8), (278., -35., 9), (156., -35., 5), (180., -25., 3)] {
            for i in 0..n {
                let (t, v, w) = (a + i as f64 * 5.84, s + rng.next() * 5.4 - 2.7, 4.7 + rng.next() * 3.8);
                let p = point(t, v, 0.);
                if !land.planting_clear(p.x, p.z, w) {
                    continue;
                }
                tree(b, p.x, level(t, v), p.z, 6. + rng.next() * 4., &rng, w, false);
                for j in [-1., 1.] {
                    let (u, z) = (t + 2. * j, v + rng.next() * 4. - 2.);
                    let q = point(u, z, 0.);
                    if land.planting_clear(q.x, q.z, 2.3) {
                        tree(b, q.x, level(u, z), q.z, 1.4 + rng.next() * 1.2, &rng, 2.3, true);
                    }
                }
            }
        }
    }
    /// Whether the platform model stands where a record does.
    pub fn on_station(&self, row: &SeoulBlock) -> bool {
        self.station.as_ref().is_some_and(|s| s.covers(row.x, row.z, row.w, row.l, row.yaw * 0.001))
    }
    /// The web defaults are no land and `clear = -Infinity`.
    pub fn building(&mut self, row: &SeoulBlock, ground: f64, mode: LightMode, land: Option<&dyn Land>, clear: f64) {
        let near = land.is_some();
        let SeoulBlock { x, z, w, l, yaw, kind: usage, floors: levels, number, .. } = *row;
        let ring = row.outline.as_deref();
        let angle = yaw * 0.001;
        let code = self.batch.course.line.code.as_str();
        let at = |list: &[(f64, f64)]| list.contains(&(x, z));
        if self.station.as_ref().is_some_and(|s| s.covers(x, z, w, l, angle)) || at(&[(-3337., 5122.)]) {
            return;
        }
        if code.starts_with("K1") && gyeongin_hall_row(x, z) {
            return;
        }
        // Fronts that only the app draws.
        if !WEB_LOOK && (code.starts_with("K1") && at(&K1_FRONTS) || (code.starts_with("K1") || code.starts_with("Kc")) && at(&YONGSAN)) {
            return;
        }
        if code == "Kh" && at(&GYEONGGANG_HALLS) || code == "K7" && (at(&JABEOLLE) || at(&JANGAM) || at(&DOBONGSAN)) || code == "K8" && at(&[NAMWIRYE]) {
            return;
        }
        if named_building(&self.batch, row, ground, mode) {
            return;
        }
        // The station and embedded service wing at Noryangjin are part of
        // its platform model. Suppress both rectangles at every detail level.
        if at(&[(-3105., 5744.), (-3089., 5725.)]) && self.batch.course.track.han.is_some() {
            return;
        }
        self.material = seoul_facade(&self.batch.kit, mode);
        if at(&[(-1868., 4557.)]) {
            return self.saenamteo(ground, mode);
        }
        let Self { batch, fronts, shops, walls, contact, .. } = self;
        let b: &Batch = batch;
        let day = mode == LightMode::Day;
        let rng = block_random(row);
        let area = w * l;
        let rural = yeoncheon_form(row);
        let shaft = station_tower(x, z);
        let h = shaft.map_or_else(|| height_with(row, &rng, rural), |shaft| shaft.base);
        let front = station_front(x, z);
        let apt = front.is_none() && (usage == 1. || usage == 0. && h > 28. && js::max(w, l) > 2. * js::min(w, l));
        let office = !apt && (usage == 2. || h >= 27.);
        let hotel = if usage == 2. { dragon_city(x, z) } else { None };
        let bridge = hotel == Some(Hotel::Bridge);
        let floors = if let Some(shaft) = shaft {
            shaft.levels
        } else if bridge {
            4.
        } else if rural.is_some_and(|r| r.shed) {
            1.
        } else {
            js::or(levels, js::max(1., js::round(h / if office { 4. } else { 3. })))
        };
        let top = ground + h;
        let style_seed = (js::imul(js::to_int32(x) >> 6, 4193) ^ js::imul(js::to_int32(z) >> 6, 9209)) as u32 as usize;
        let estate = if apt { ichon_estate(x, z) } else { None };
        let crown = if h >= 175. { tower_type(x, z) } else { None };
        let accent: u32 = match estate {
            Some(e) => [0x71868b, 0x5f8b83, 0x8897ab, 0x83a46a][e],
            None => [0x8ea0ac, 0xa38172, 0x627d85, 0x7e8685, 0x9a8a6d][style_seed % 5],
        };
        let modern = apt && h > 65. && style_seed % 3 != 2;
        let plain = rural.is_none() && hotel.is_none() && !apt;
        let retail = plain && usage != 3. && h > 5. && h <= 26. && area >= 115.;
        let sill = js::min(h * 0.1, 0.68);
        let mut store = false;
        if let Some(land) = land
            && plain
            && let Some(site) = storefront_site(row, h)
        {
            let ceiling = ground + sill + (h - sill) / floors - 0.05;
            store = fronts.get_or_insert_with(Storefronts::default).add(&b, &site, ceiling, land, mode);
        }
        let mut tenanted = false;
        if let Some(land) = land
            && plain
            && !store
            && usage != 3.
        {
            let tenants = shops_at(x, z);
            tenanted = !tenants.is_empty();
            if tenanted {
                let layout = shop_layout(row, tenants, floors);
                if !layout.is_empty() {
                    shops.get_or_insert_with(Shopfronts::default).add(&b, &layout, ground + sill, (h - sill) / floors, land, mode);
                }
            }
        }
        // Unmapped buildings only receive a generic shop on one street-facing
        // wall. Keep blind ends, back alleys and hillside blocks free of signs.
        let mut generic = near && !store && !tenanted && retail;
        let fascia = (mix(x, 7573, z, 179) & 7) as usize;
        let (c, s) = (js::cos(angle), js::sin(angle));
        let mut outline: Vec<Vector2> = match ring {
            Some(ring) => ring.chunks_exact(2).map(|p| Vector2::new(x + p[0], z + p[1])).collect(),
            None => [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
                .map(|[a, b]: [f64; 2]| Vector2::new(x + (c * a * w - s * b * l) * 0.5, z + (s * a * w + c * b * l) * 0.5))
                .to_vec(),
        };
        if !is_clock_wise(&outline) {
            outline.reverse();
        }
        let tone: [u32; 4] = if apt {
            [0xf5f5ef, 0xfff7e9, 0xe4edef, 0xf3e7d5]
        } else if office {
            [0xe7edf5, 0xd2e8ea, 0xb9cece, 0xdfddd1]
        } else {
            [0xe0d9ce, 0xe7d2bd, 0xe4e7eb, 0xdadbdc]
        };
        let mut color = Color::of(tone[(rng.next() * 4.).floor() as usize]);
        let roof: u32 = if office {
            [0x73777d, 0x7e8187, 0x858781][style_seed % 3]
        } else {
            [0x507c70, 0x767e7a, 0x847c76, 0x648d83][style_seed % 4]
        };
        // Neighbours paint their roofs years apart: a third in green, most of it
        // bleached, the rest bare or grey. The shares are estimates.
        let roof = if office || apt || h > 32. {
            roof
        } else {
            const ROOFS: [u32; 12] = [
                0x5f7a6c, 0x74897b, 0x85948a, 0x6b8073, 0x7c7e7a, 0x8d8a83, 0x9b978e, 0x6f7170, 0x85807a, 0xa19b90, 0x7a6d64, 0x908c86,
            ];
            ROOFS[(mix(x, 3571, z, 911) >> 5) as usize % ROOFS.len()]
        };
        let district = if !apt && rural.is_none() && h <= 20. && js::max(w, l) <= 32. { roof_district(x, z) } else { None };
        // Surveyed towers, hotels and station fronts keep their own cladding.
        let bare = shaft.is_none() && front.is_none() && hotel.is_none();
        let seed = ((js::imul(js::to_int32(x), 2371) ^ js::imul(js::to_int32(z), 6043)) as u32 >> 4) as usize;
        // Lower shops and workshops follow the same views. Half of the small ones stay brick.
        let small = h < 14. && area < 300.;
        let cladding = if office && bare && crown.is_none() {
            Some(if h >= 60. { TOWERS[seed % TOWERS.len()] } else { seed % OFFICES.len() })
        } else if office || apt || rural.is_some() || !bare || usage == 3. {
            None
        } else if !small {
            Some(BLOCKS[seed % BLOCKS.len()])
        } else {
            (seed % 2 == 1).then(|| HOUSES[(seed >> 1) % HOUSES.len()])
        }
        .map(|i| OFFICES[i]);
        if let Some((_, tone, gain)) = cladding {
            color.set(tone).multiply_scalar(gain);
        }
        if let Some(shaft) = shaft {
            color.set(if shaft.techno { 0xdde1e1 } else { 0x9ac9c6 });
        }
        let roof = if let Some(front) = front {
            color.set(if front == Front::Shops { 0xd7c8b7 } else { 0xf3f1e9 });
            Color::of(0x53806a)
        } else if let Some(blue) = district {
            Color::of([0x5f947a, 0x589875, 0x77a98f, 0x4b8260, 0x649985, 0x959996,
                if blue { 0x3589a6 } else { 0x7b9f85 }, if blue { 0x497c98 } else { 0x9a9489 }][fascia])
        } else {
            Color::of(roof)
        };
        if let Some(crown) = crown {
            color.set(match crown {
                Tower::Parc => 0xacc6d3,
                Tower::Conrad => 0x8b9caa,
                Tower::Ifc => 0xe3f1ff,
            });
        }
        if let Some(hotel) = hotel {
            color.set(if hotel == Hotel::Bands { 0xe7f6ff } else { 0xb4cce5 });
        }
        if let Some(estate) = estate {
            color.set([0xf6f5ea, 0xe3efe7, 0xf5e9d8, 0xf8efd9][estate]);
        }
        let plinth = Color::of(if apt { 0x8b857d } else { 0x6f6c67 });
        let signs = Color::of(0xffffff);
        let foot: Option<Vec<f64>> = land.map(|land| outline.iter().map(|p| pavement(land, p.x, p.y)).collect());
        for i in 0..outline.len() {
            let (a, e) = (outline[i], outline[(i + 1) % outline.len()]);
            let length = a.distance_to(e);
            let (dx, dz) = ((e.x - a.x) / length, (e.y - a.y) / length);
            if !js::truthy(length) {
                continue;
            }
            let turn = -js::atan2(dz, dx);
            if let Some(land) = land
                && !bridge
                && length >= 5.
                && h > 6.
            {
                contact.edge(land, a, e, dx, dz, h);
            }
            let side = apt && length < js::min(16., js::max(w, l) * 0.55) && (dx * c + dz * s).abs() < 0.64;
            let style = if let Some(rural) = rural {
                if rural.shed { STORAGE } else { BRICK }
            } else if side {
                END
            } else if apt {
                if modern && i % 3 == 1 {
                    SHOPS
                } else if dx > 0. {
                    BALCONY
                } else {
                    STAIRS
                }
            } else if usage == 3. {
                STORAGE
            } else if let Some((style, ..)) = cladding {
                style
            } else if office {
                GLASS
            } else if h < 14. && area < 300. {
                BRICK
            } else {
                SHOPS
            };
            let daelim = estate == Some(0) && style == STAIRS;
            let cores = if daelim {
                if number == 101. {
                    2.
                } else if number == 102. {
                    4.
                } else {
                    3.
                }
            } else {
                js::max(1., js::round(length / 19.))
            };
            let module = if style == STAIRS {
                8.
            } else if style == GLASS {
                7.4
            } else {
                6.2
            };
            let units = js::max(1., js::round(length / module));
            // Whole modules shift the shader's bay hash between buildings without
            // moving a mullion or changing the number of texture samples.
            let u = (rng.next() * 128.).floor() * 0.25;
            let v = (rng.next() * 128.).floor() * 0.125;
            // Keep the sill level, but extend the plinth into the terrain
            // beneath each edge. Neither the hillside nor a tunnel floor is flat.
            let mut base = match &foot {
                Some(foot) => js::min(js::min(ground, foot[i]), foot[(i + 1) % foot.len()]) - 2.,
                None => ground - 15.,
            };
            if let Some(land) = land {
                let mut d = 8.;
                while d < length {
                    base = js::min(base, pavement(land, a.x + d * dx, a.y + d * dz) - 2.);
                    d += 12.;
                }
            }
            let skirt = ground + if bridge { 110. } else { js::min(h * 0.1, 0.68) };
            // A wall between two distances along this edge.
            let along = |from: f64, to: f64| ([a.x + dx * from, a.y + dz * from], [a.x + dx * to, a.y + dz * to]);
            let whole = ([a.x, a.y], [e.x, e.y]);
            if let Some(front) = front && length >= 4. {
                let (piers, low_rise) = (front == Front::Piers, front == Front::Shops);
                let bays = js::max(1., js::round(length / if piers { 3.4 } else { 5.8 }));
                let (span, step) = (length / bays, (top - skirt) / floors);
                let short = length < 13. && !low_rise;
                let trim = |start: f64, width: f64, y: f64, height: f64, depth: f64, tone: u32| {
                    let mid = start + width * 0.5;
                    let (px, pz) = (a.x + dx * mid - dz * depth * 0.33, a.y + dz * mid + dx * depth * 0.33);
                    b.block(Mat::BASE, px, y, pz, width, height, depth, tone, turn);
                };
                walls.wall(Wall {
                    a: whole.0, b: whole.1, y: skirt, high: top, style: if low_rise { SHOPS } else { GLASS },
                    uv: [u, u + bays * 0.25, v, v + floors * 0.125], shade: color, bottom: 0.69,
                });
                if near {
                    for j in 0..=bays as usize {
                        let width = span * if short { 0.47 } else if piers { 0.26 } else if low_rise { 0.09 } else { 0.035 };
                        let offset = js::min(length - width, js::max(0., j as f64 * span - width / 2.));
                        trim(offset, width, (skirt + top) / 2., top - skirt, if piers { 0.44 } else { 0.23 }, if low_rise { 0xbcafa1 } else { 0xe0e0d9 });
                    }
                    for j in 1..=floors as usize {
                        let high = skirt + step * j as f64;
                        let height = step * if front == Front::Terminal { 0.52 } else if short { 0.43 } else if piers { 0.21 } else { 0.36 };
                        trim(0., length, high - step * 0.115, height, 0.29, if low_rise { 0x967566 } else { 0xe1e1d9 });
                    }
                    trim(0., length, top + 0.41, 0.86, 0.46, 0xdddeda);
                    if front == Front::Terminal && length > 90. && dz < -0.85 {
                        let plant = random(214.);
                        let point = |u: f64, v: f64, y| v3(a.x + dx * u - dz * v, y, a.y + dz * u + dx * v);
                        for u in [length * 0.24, length * 0.67] {
                            let panel = |key, v, y, w, h, l, tone: u32| {
                                let p = point(u, v, ground + y);
                                b.block(key, p.x, p.y, p.z, w, h, l, tone, turn);
                            };
                            for j in 0..7 {
                                panel(Mat::CEMENT, 4.18 - j as f64 * 0.33, 0.169 * (j as f64 + 1.) - 0.47, 16., 0.94, 0.332, 0x969591);
                            }
                            panel(Mat::BASE, 1.03, 0.57, 16., 1.226, 2.06, 0xb7b6ae);
                            panel(Mat::STEEL, 0.26, 3.22, 16.2, 4.06, 0.27, 0x345366);
                            for j in -4..=4 {
                                let p = point(u + j as f64 * 1.8, 0.43, ground + 3.16);
                                b.block(Mat::STEEL, p.x, p.y, p.z, 0.083, 3.95, 0.1, 0xc6cccc, turn);
                            }
                            for j in [-1., 1.] {
                                let col = |v, y| point(u + j * 7.48, v, ground + y);
                                b.rod(Mat::CEMENT, col(1.41, 1.16), col(1.41, 5.22), 0.52, 0xe3e2dc, 0.);
                                b.rod(Mat::STEEL, col(2.07, 2.11), col(4.29, 1.02), 0.042, 0xb7c0c2, 0.);
                                for k in 0..4 {
                                    let (v, rise) = (2.07 + k as f64 * 0.74, k as f64 * 0.362);
                                    b.rod(Mat::STEEL, col(v, 1.18 - rise), col(v, 2.11 - rise), 0.039, 0xb7c0c2, 0.);
                                }
                            }
                            panel(Mat::BASE, 1.14, 5.25, 17.34, 0.37, 2.48, 0xe4e3de);
                            panel(Mat::LAMP, 1.52, 5.04, 13.86, 0.079, 0.134, 0xffefce);
                        }
                        for u in [8., 39., 48., 87., 96.] {
                            let p = point(u, 2.19, 0.);
                            if b.on_street(p.x, p.z, 1.44) {
                                continue;
                            }
                            let y = pavement(land.unwrap(), p.x, p.z);
                            b.block(Mat::CEMENT, p.x, y - 0.07, p.z, 5.54, 1.11, 1.5, 0xadaaa1, turn);
                            for j in [-1., 0., 1.] {
                                let q = point(u + j * 1.69, 2.19, y);
                                let (h, width) = if j == 0. { (5.14, 3.72) } else { (1.27, 1.94) };
                                tree(b, q.x, y + 0.49, q.z, h, &plant, width, j != 0.);
                            }
                        }
                    }
                }
            } else if daelim {
                // Ichon Daelim's rail-facing elevation has broad white piers,
                // brown lower floors and green heads above the stair windows.
                // https://v.daum.net/v/20180601094405539
                let (step, span) = ((top - skirt) / floors, length / cores);
                let (brown, lime) = (Color::of(0xbd9a85), Color::of(0xb8cb8e));
                for j in 0..cores as usize {
                    let j = j as f64;
                    for (from, to, sheet) in
                        [(0., 0.14, BALCONY), (0.14, 0.36, END), (0.36, 0.64, STAIRS), (0.64, 0.86, END), (0.86, 1., BALCONY)]
                    {
                        let (p, q) = along((j + from) * span, (j + to) * span);
                        let head = if sheet == STAIRS { lime } else { color };
                        for (lo, hi, tone) in [(0., 3., brown), (3., floors - 4., color), (floors - 4., floors, head)] {
                            let first = u + j * 0.25 + js::round(from * 10.);
                            walls.wall(Wall {
                                a: p,
                                b: q,
                                y: skirt + lo * step,
                                high: skirt + hi * step,
                                style: sheet,
                                uv: [first, first + 0.25, v + lo * 0.125, v + hi * 0.125],
                                shade: tone,
                                bottom: if js::truthy(lo) { 0.95 } else { 0.62 },
                            });
                        }
                    }
                    if near {
                        for f in [0.245, 0.755] {
                            let offset = (j + f) * span;
                            let mut k = 0.;
                            while k < floors {
                                let y = skirt + (k + 0.57) * step;
                                let (px, pz) = (a.x + dx * offset - dz * 0.08, a.y + dz * offset + dx * 0.08);
                                b.block(Mat::PAINT, px, y, pz, 0.76, 0.51, 0.12, 0x405159, turn);
                                k += 1.;
                            }
                        }
                    }
                }
            } else if hotel == Some(Hotel::Fins) && (if w > 40. { dz < -0.9 } else { dz > 0.9 }) {
                let shade = Color::of(0xede4cd);
                walls.wall(Wall { a: whole.0, b: whole.1, y: skirt, high: top, style: END, uv: [0., 0.25, 0., 0.125], shade, bottom: 0.87 });
            } else {
                walls.wall(Wall {
                    a: whole.0,
                    b: whole.1,
                    y: skirt,
                    high: top,
                    style: if hotel.is_some() { BLUE_GLASS } else { style },
                    uv: [u, u + units * 0.25, v, v + floors * 0.125],
                    shade: color,
                    bottom: 0.5,
                });
            }
            if !bridge {
                let low = js::max(clear, base);
                if near && length >= 8. && skirt - low > 5.5 && rural.is_none() {
                    // On steep sites the downhill foundation can be several storeys
                    // tall. Divide it into concrete lifts with recessed-looking joints
                    // in the existing facade mesh, keeping the original footprint.
                    let bays = (length / 5.).ceil();
                    for j in 0..bays as usize {
                        let (start, stop) = (j as f64 * length / bays, (j + 1) as f64 * length / bays);
                        let mut panel = |from: f64, to: f64, y: f64, high: f64, shade: Color, light: f64| {
                            // The product is the other way round than in `along`, with the same result.
                            let (p, q) = along(from, to);
                            walls.wall(Wall { a: p, b: q, y, high, style: END, uv: [0., 0.125, 0., 0.125], shade, bottom: light });
                        };
                        let concrete = *plinth.clone().multiply_scalar(1.18 + ((j + style_seed) % 3) as f64 * 0.07);
                        panel(start, start + 0.075, low, skirt, plinth, 0.45);
                        let mut y = skirt;
                        while y > low {
                            let bottom = js::max(low, y - 3.2);
                            let joint = js::max(bottom, y - 0.105);
                            panel(start + 0.075, stop, joint, y, plinth, 0.45);
                            if bottom < joint {
                                panel(start + 0.075, stop, bottom, joint, concrete, if bottom == low { 0.38 } else { 0.83 });
                            }
                            y -= 3.2;
                        }
                    }
                } else {
                    let uv = [0., 0.125, 0., 0.125];
                    walls.wall(Wall { a: whole.0, b: whole.1, y: low, high: skirt, style: END, uv, shade: plinth, bottom: 0.34 });
                }
            }
            if let Some(land) = land
                && generic
                && length > 7.
                && b.on_street((a.x + e.x) * 0.5 - 3.8 * dz, (a.y + e.y) * 0.5 + 3.8 * dx, 3.1)
            {
                generic = false;
                let width = js::min(9.8, length * 0.84);
                let left = (length - width) * 0.5;
                let (sx, sz, yaw) = (a.x + left * dx - 0.16 * dz, a.y + left * dz + 0.16 * dx, turn);
                let (col, line) = ((fascia % 2) as f64 * 0.5, (3 - fascia / 2) as f64 * 0.0625);
                let (mx, mz) = (sx + dx * width * 0.5, sz + dz * width * 0.5);
                let front = ([sx, sz], [sx + dx * width, sz + dz * width]);
                walls.wall(Wall {
                    a: front.0,
                    b: front.1,
                    y: ground + 3.1,
                    high: ground + 4.16,
                    style: LABELS,
                    uv: [col + 0.006, col + 0.494, line + 0.003, line + 0.059],
                    shade: signs,
                    bottom: 0.87,
                });
                b.block(Mat::BASE, mx, ground + 3.02, mz, width + 0.3, 0.12, 0.61, accent, yaw);
                b.block(Mat::BASE, mx, ground + 4.23, mz, width + 0.27, 0.13, 0.44, 0xcac8bd, yaw);
                // Recessed entrance glazing, stainless frames and a sloping awning.
                // Seoul's older small commercial blocks open directly onto the walk.
                let window_height = ground + 2.97;
                let threshold = js::min(ground + 1.23, js::max(ground + 0.21, land.ground(mx, mz) + 0.24));
                walls.wall(Wall {
                    a: front.0,
                    b: front.1,
                    y: threshold,
                    high: window_height,
                    style: SHOPS,
                    uv: [u, u + 0.25, v, v + 0.125],
                    shade: signs,
                    bottom: 0.66,
                });
                let count = js::max(4., js::round(width / 1.24));
                for k in 0..=count as usize {
                    let q = width * (k as f64 / count - 0.5);
                    let post = if k % 2 == 1 { 0.064 } else { 0.105 };
                    b.block(
                        Mat::BASE,
                        mx + q * dx - 0.069 * dz,
                        (window_height + threshold) * 0.5,
                        mz + q * dz + 0.069 * dx,
                        post,
                        window_height - threshold,
                        0.12,
                        0x38464b,
                        yaw,
                    );
                }
                let clear = !b.on_street(mx - 1.08 * dz, mz + 1.08 * dx, 0.16) && !land.on_track(mx, mz, width, 3.6, -yaw);
                if clear {
                    let color = [0x356d59, 0x99392b, 0x255581, 0x5a4234, 0x48525a, 0x983a26, 0x3c7375, 0x434552][fascia];
                    // A level storefront may have its downhill corner above the street.
                    // Extend the existing threshold block to meet the rendered slope.
                    let mut foot = threshold - 0.298;
                    for q in [-width / 2., width / 2.] {
                        foot = js::min(foot, pavement(land, mx + dx * q - dz * 1.19, mz + dz * q + dx * 1.19) - 0.12);
                    }
                    let sill = threshold - 0.018;
                    b.block(Mat::BASE, mx - dz * 0.56, (sill + foot) / 2., mz + dx * 0.56, width, sill - foot, 1.26, 0x958e82, yaw);
                    let fitting = |key, q, r, y, w, h, l, tone: u32| {
                        b.block(key, mx + q * dx - r * dz, y, mz + q * dz + r * dx, w, h, l, tone, yaw);
                    };
                    if district == Some(true) && x < 7500. {
                        for j in [-1., 1.] {
                            let q = j * (width / 2. - 0.32);
                            fitting(Mat::BASE, q, 0.191, (threshold + ground + 4.39) / 2., 0.54, ground + 4.39 - threshold, 0.27, 0x2b484c);
                            for v in [-0.16, 0., 0.16] {
                                fitting(Mat::STEEL, q + v, 0.36, ground + 2.16, 0.057, 3.18, 0.109, 0x536367);
                            }
                        }
                    } else if district == Some(true) && h > 6.36 {
                        let q = width / 2. - 0.41;
                        for y in [4.49, 5.96] {
                            fitting(Mat::STEEL, q, 0.515, ground + y, 0.105, 0.073, 1.04, 0x35383c);
                        }
                        fitting(Mat::BASE, q, 0.766, ground + 5.22, 0.21, 1.44, 0.64, 0xcf4344);
                        for j in [-1., 1.] {
                            let lit = if day { 0xeacfc2 } else { 0xffdbab };
                            fitting(Mat::LIGHT, q + j * 0.115, 0.766, ground + 5.22, 0.023, 1.32, 0.53, lit);
                            for y in [4.91, 5.22, 5.53] {
                                fitting(Mat::BASE, q + j * 0.129, 0.766, ground + y, 0.014, 0.13, 0.24, 0xa53732);
                            }
                        }
                    } else if district == Some(false) && (x - 6165.).abs() < 150. && (z + 9678.).abs() < 290. && fascia % 4 != 0 {
                        let q = -width * 0.265;
                        fitting(Mat::BASE, q, 0.64, sill + 0.43, 2.43, 0.86, 0.83, 0x96352f);
                        fitting(Mat::STEEL, q, 0.64, sill + 0.903, 2.52, 0.086, 0.91, 0xbec2be);
                        for i in -2..=2 {
                            let tone = if i % 2 != 0 { 0x9eac53 } else { 0xf5c85c };
                            fitting(Mat::BASE, q + i as f64 * 0.472, 0.64, sill + 1.019, 0.427, 0.146, 0.64, tone);
                        }
                    }
                    // The pavement of a street on a slope can lie well above the
                    // ground a building stands on. An awning there hangs at the
                    // height of a head: exit 1 of Hak-dong.
                    let headroom = || {
                        [-width / 2., 0., width / 2.].into_iter().all(|q| {
                            let walk = land.paving(mx + dx * q - dz * 1.24, mz + dz * q + dx * 1.24);
                            ground + 2.52 - walk > 2.
                        })
                    };
                    if fascia % 4 != 0 && (plain_halls() || headroom()) {
                        let q = *Quaternion::default().set_from_euler(Euler::ordered(0.24, yaw, 0., Order::YXZ));
                        let centre = v3(mx - 0.58 * dz, ground + 2.86, mz + 0.58 * dx);
                        let m = *Matrix4::new().compose(centre, q, v3(width + 0.38, 0.116, 1.36));
                        b.add(&AWNING, Mat::BASE, &m, color);
                        b.block(Mat::BASE, mx - 1.21 * dz, ground + 2.64, mz + 1.21 * dx, width + 0.38, 0.23, 0.076, color, yaw);
                        let lamp = if day { 0xbdb9ad } else { 0xf9d79f };
                        b.block(Mat::LIGHT, mx - 0.41 * dz, ground + 2.71, mz + 0.41 * dx, width * 0.73, 0.03, 0.09, lamp, yaw);
                    }
                }
            }
            if apt && h > 28. && length > 12. {
                // Consistent colour by block, distinct projecting return walls.
                let width = js::min(length * 0.14, if modern { 2.5 } else { 1.15 });
                let (x0, z0) = (a.x + dx * width * 0.5, a.y + dz * width * 0.5);
                b.block(Mat::BASE, x0, ground + h * 0.495, z0, width, h * 0.99, 0.35, accent, turn);
                if near && modern {
                    b.block(Mat::BASE, (a.x + e.x) * 0.5, top - 0.38, (a.y + e.y) * 0.5, length, 1.16, 1.28, accent, turn);
                    b.block(Mat::BASE, x0, top + 0.72, z0, width + 0.26, 2., 1.14, accent, turn);
                }
            }
            if near && side && js::truthy(number) && length > 7. && h > 19. {
                let digits = js::string(number);
                let n = digits.len() as f64;
                let size = js::min(1.85, length / (n + 1.));
                let lo = top - h * 0.24;
                if let Some(estate) = estate {
                    let offset = length / 2. - size * 1.73;
                    let (ax, az) = (a.x + offset * dx - 0.061 * dz, a.y + offset * dz + 0.061 * dx);
                    let (u, v) = (0.5 + (estate % 2) as f64 * 0.25, 0.5 - (estate / 2) as f64 * 0.125);
                    walls.wall(Wall {
                        a: [ax, az],
                        b: [ax + dx * size * 3.46, az + dz * size * 3.46],
                        y: lo + size * 1.36,
                        high: lo + size * 3.07,
                        style: LABELS,
                        uv: [u + 0.005, u + 0.245, v - 0.12, v - 0.005],
                        shade: color,
                        bottom: 1.,
                    });
                }
                for (i, digit) in digits.bytes().enumerate() {
                    let offset = length / 2. + (i as f64 - n / 2.) * size;
                    let (ax, az) = (a.x + offset * dx - 0.055 * dz, a.y + offset * dz + 0.055 * dx);
                    let digit = digit - b'0';
                    let (left, up) = ((digit % 4) as f64 * 0.25, 1. - (digit / 4) as f64 * 0.25);
                    walls.wall(Wall {
                        a: [ax, az],
                        b: [ax + dx * size, az + dz * size],
                        y: lo,
                        high: lo + size * 1.34,
                        style: LABELS,
                        uv: [left + 0.01, left + 0.24, up - 0.24, up - 0.01],
                        shade: color,
                        bottom: 1.,
                    });
                }
            }
            if near && side && length > 9. && h > 20. {
                b.block(Mat::BASE, a.x + dx * 0.9 - dz * 0.16, ground + h * 0.5, a.y + dz * 0.9 + dx * 0.16, 1.8, h + 0.3, 0.48, accent, turn);
                let mut j = 1.;
                while j < floors {
                    let y = ground + (j + 0.48) * h / floors;
                    b.block(Mat::PAINT, a.x + dx * 0.88 - dz * 0.43, y, a.y + dz * 0.88 + dx * 0.43, 0.68, 0.93, 0.08, 0x293c4b, turn);
                    j += 1.;
                }
            }
            if let Some(land) = land
                && apt
                && length > 13.
                && h > 18.
            {
                let n = cores;
                if let Some(estate) = estate
                    && !daelim
                {
                    // The long slabs beside the north abutment have projecting
                    // floor edges, with alternating recessed stair / gallery bays.
                    let (mx, mz) = ((a.x + e.x) / 2., (a.y + e.y) / 2.);
                    let projection = if estate == 1 && style == STAIRS { 1.15 } else { 0.48 };
                    let mut j = 1.;
                    while j < floors {
                        let y = ground + j * h / floors;
                        let tone = if j < 3. { accent } else { 0xd5d6cd };
                        let (px, pz) = (mx - dz * projection * 0.46, mz + dx * projection * 0.46);
                        b.block(Mat::BASE, px, y, pz, length + 0.1, 0.19, projection + 0.16, tone, turn);
                        if projection > 1. {
                            b.block(Mat::BASE, mx - dz * projection, y + 0.63, mz + dx * projection, length, 0.96, 0.17, 0xccd6ce, turn);
                        }
                        j += 1.;
                    }
                    for j in 0..=(n * 2.) as usize {
                        let offset = j as f64 * length / (n * 2.);
                        let (width, tone) = if j % 2 == 1 { (0.36, 0xf2eee2) } else { (0.67, accent) };
                        let (px, pz) = (a.x + dx * offset - dz * 0.37, a.y + dz * offset + dx * 0.37);
                        b.block(Mat::BASE, px, ground + h * 0.5, pz, width, h + 0.58, projection + 0.32, tone, turn);
                    }
                }
                for j in 0..n as usize {
                    let mid = (j as f64 + 0.5) * length / n;
                    let (mx, mz) = (a.x + dx * mid, a.y + dz * mid);
                    if style != STAIRS {
                        b.block(Mat::BASE, mx - dz * 0.26, ground + h * 0.5, mz + dx * 0.26, 0.66, h + 0.38, 0.8, color, turn);
                        continue;
                    }
                    if daelim {
                        for sign in [-1., 1.] {
                            let d = sign * length / n * 0.14;
                            b.block(Mat::BASE, mx + dx * d - dz * 0.21, ground + h * 0.5, mz + dz * d + dx * 0.21, 0.34, h, 0.64, color, turn);
                            b.block(Mat::BASE, mx + dx * d - dz * 0.31, top - 5., mz + dz * d + dx * 0.31, 0.54, 10., 0.86, 0x9eb671, turn);
                        }
                    } else {
                        b.block(Mat::BASE, mx - dz * 0.61, ground + h * 0.5, mz + dx * 0.61, 2.45, h + 1.1, 1.42, color, turn);
                    }
                    b.block(Mat::BASE, mx + dz * 0.7, top + 1.34, mz - dx * 0.7, 4.3, 3.5, 5.1, 0xafb4ae, turn);
                    b.block(Mat::BASE, mx + dz * 0.7, top + 3.13, mz - dx * 0.7, 4.6, 0.27, 5.5, 0x5c6b6c, turn);
                    if !b.on_street(mx - 2.1 * dz, mz + 2.1 * dx, 0.7) && !land.on_track(mx, mz, 6.2, 6.2, -turn) {
                        let pad = land.ground(mx - 1.51 * dz, mz + 1.51 * dx);
                        b.block(Mat::BASE, mx - 1.42 * dz, pad + 0.081, mz + 1.42 * dx, 4.72, 0.26, 2.97, 0x9e978c, turn);
                        b.block(Mat::BASE, mx - 1.35 * dz, pad + 1.44, mz + 1.35 * dx, 1.98, 2.43, 0.18, 0x24303a, turn);
                        b.block(Mat::BASE, mx - 1.82 * dz, pad + 3.31, mz + 1.82 * dx, 4.15, 0.41, 2.58, accent, turn);
                        for s in [-1., 1.] {
                            let (px, pz) = (mx + s * 1.74 * dx - 2.7 * dz, mz + s * 1.74 * dz + 2.7 * dx);
                            b.block(Mat::BASE, px, pad + 1.64, pz, 0.31, 3.1, 0.35, 0xafa89f, turn);
                        }
                    }
                }
            }
            if near && rural.is_none() && front.is_none() && length > 6. {
                let (offset, depth) = if district.is_some() { (0.33, 0.76) } else { (0.14, 0.36) };
                b.block(Mat::BASE, (a.x + e.x) / 2., top + offset, (a.y + e.y) / 2., length + 0.21, depth, 0.44, color, turn);
            }
        }
        if near || shaft.is_some() || h < 20. || ring.is_none() {
            let k = walls.next();
            for point in &outline {
                walls.point(point.x, point.y, top, 0.03, 0.03, END, roof, 1.);
            }
            if ring.is_none() {
                walls.indices.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
            } else {
                for face in triangulate_shape(&mut outline, &mut []) {
                    walls.indices.extend(face.map(|i| k + i as u32));
                }
            }
        }
        if near && ring.is_none() && hotel.is_none() && rural.is_none() && estate != Some(0) && w > 7. && l > 6. {
            let roof_box = |u: f64, v: f64, y: f64, width: f64, height: f64, depth: f64, tone: u32| {
                b.block(Mat::BASE, x + c * u - s * v, top + y, z + s * u + c * v, width, height, depth, tone, -angle)
            };
            let (core_w, core_l) = (js::min(6., w * 0.34), js::min(6., l * 0.45));
            roof_box(0., 0., 1.2, core_w, 2.65, core_l, 0xa4a29c);
            if district.is_some() && w < 30. {
                roof_box(0., 0., 2.58, core_w + 0.28, 0.16, core_l + 0.28, roof.get_hex() as u32);
                roof_box(0., -core_l * 0.5, 1.12, 1.14, 2.25, 0.14, 0x525c5c);
                if w >= 12. && l >= 9. && fascia <= 3 {
                    let (u, v) = (w * 0.35, -l * 0.27);
                    roof_box(u, v, 0.31, 1.45, 0.66, 2.82, 0xa48c78);
                    let garden = random(x);
                    for offset in [-0.71, 0.71] {
                        tree(b, x + c * u - s * (v + offset), top + 0.57, z + s * u + c * (v + offset), 1.5, &garden, 1.76, false);
                    }
                }
            }
            if front == Some(Front::Piers) {
                let tank = |h: f64| v3(x + c * 5. - s * 3., top + h, z + s * 5. + c * 3.);
                roof_box(5., 3., 0.32, 2.95, 0.66, 2.95, 0x696b69);
                b.rod(Mat::BASE, tank(0.6), tank(2.68), 1.29, 0xc0bfba, 0.);
                for level in [0.67, 1.72, 2.67] {
                    b.rod(Mat::STEEL, tank(level), tank(level + 0.095), 1.34, 0x747771, 0.);
                }
                roof_box(-4.8, -4.8, 0.3, 5.7, 0.62, 1.43, 0x96785d);
                let garden = random(x);
                for i in 0..5 {
                    let offset = -7. + i as f64 * 1.1;
                    let (px, pz) = (x + c * offset + s * 4.8, z + s * offset - c * 4.8);
                    tree(b, px, top + 0.5, pz, 1.6 + garden.next() * 0.8, &garden, 1.8, false);
                }
                for u in [2., 6.] {
                    for v in [-5.9, -3.8] {
                        roof_box(u, v, 1.22, 0.12, 2.5, 0.12, 0x694f40);
                    }
                }
                for v in [-5.9, -3.8] {
                    roof_box(4., v, 2.47, 4.7, 0.17, 0.17, 0x826550);
                }
                for i in 0..9 {
                    roof_box(1.8 + i as f64 * 0.55, -4.85, 2.61, 0.18, 0.16, 2.94, 0x8e6b51);
                }
            }
            let mut i = 0.;
            while i < js::min(3., w / 8.) {
                let offset = i * 1.58 - w * 0.23;
                roof_box(offset, l * 0.31, 0.58, 1.36, 1.18, 0.75, 0xd4d5ce);
                i += 1.;
            }
            if w >= 30. && l >= 14. && crown.is_none() {
                // Leave the stair core and condenser access lane clear. Low modular
                // banks are illustrative, not surveyed equipment or extra storeys.
                roof_box(0., 0., 2.59, core_w + 0.42, 0.16, core_l + 0.42, 0xd7d5cb);
                roof_box(0., -core_l * 0.5, 1.12, 1.25, 2.24, 0.14, 0x535e60);
                let sign = if js::to_int32(x + z) & 1 == 1 { 1. } else { -1. };
                let span = js::min(16., w * 0.5 - 6.);
                let u = sign * (4.4 + span * 0.5);
                if !apt && l >= 18. && fascia < 4 {
                    for v in [-3.2, 0., 3.2] {
                        roof_box(u, v, 0.24, span, 0.43, 2.42, 0x838d91);
                        for j in -1..=1 {
                            roof_box(u + j as f64 * span / 3., v, 0.5, span / 3. - 0.13, 0.11, 2.23, 0x314e66);
                        }
                    }
                } else {
                    let count = js::min(4., (span / 3.).floor());
                    roof_box(u, 0., 0.16, count * 3., 0.32, 3.65, 0x666b68);
                    for j in 0..count as usize {
                        let q = u + (j as f64 - (count - 1.) * 0.5) * 3.;
                        roof_box(q, 0., 0.99, 2.42, 1.35, 3.08, 0xc3c3b9);
                        for v in [-0.71, 0.71] {
                            roof_box(q, v, 1.68, 1.51, 0.07, 1.15, 0x4b5659);
                        }
                    }
                }
            }
        }
        if h > 65. && !bridge {
            b.block(Mat::RED, outline[0].x, top + 0.53, outline[0].y, 0.68, 0.58, 0.68, 0xff6561, 0.);
        }
        if estate == Some(0) {
            ridge_roof(&b, row, top, 0x354c4d, 2.);
        }
        if let Some(rural) = rural {
            rural_roof(&b, row, top, rural.spans, rural.shed);
        }
        if hotel.is_some() {
            hotel_trim(&b, row, ground);
        }
        if crown.is_some() {
            office_crown(&b, row, ground, mode);
        }
        if let Some(shaft) = shaft {
            let Shaft { u, v, w, l, techno, .. } = shaft;
            let (cx, cz, height) = (x + c * u - s * v, z + s * u + c * v, row.h - h);
            let upper = SeoulBlock {
                x: cx, z: cz, w, l, yaw, h: height, kind: 2., floors: levels - floors, ..Default::default()
            };
            self.building(&upper, top, mode, None, top - 0.1);
            let panel = |i: f64, j: f64, y, a, b, d, tone: u32| {
                self.batch.block(Mat::BASE, cx + c * i - s * j, top + y, cz + s * i + c * j, a, b, d, tone, -angle)
            };
            if techno {
                for j in 0..=6 {
                    let q = (j as f64 - 3.) * w / 6.;
                    for side in [-1., 1.] {
                        panel(q, side * l / 2., height / 2., 1.15, height, 1.28, 0xe2dccc);
                    }
                    panel(q, 0., height + 3.2, 1.45, 6.4, 1.34, 0xdcd8c5);
                    panel(q, 0., height + 6.4, 1.45, 1.4, l + 1., 0xe2dccc);
                    for side in [-1., 1.] {
                        panel(q, side * l / 2., height + 3.2, 1.45, 6.4, 1.34, 0xdcd8c5);
                    }
                }
                panel(w * 0.44, 0., height * 0.5, w * 0.13, height + 2., l + 1.7, 0xd9d6ca);
            } else {
                for side in [-1., 1.] {
                    for q in [-0.29, 0.09, 0.22] {
                        panel(side * w * 0.5, q * l, height * 0.5, 0.4, height, 1.1, 0xafc3c4);
                    }
                }
                if near {
                    for i in 0..4 {
                        for j in 0..5 {
                            panel(50. + i as f64 * 9., 19. + j as f64 * 3., 0.46, 8.65, 0.32, 2.8, 0x394f60);
                        }
                    }
                }
            }
        }
    }
    /// Saenamteo Memorial Catholic Church. Five rising hip roofs, with the
    /// corners lifted more sharply than the centres of the tiled eaves.
    /// https://muakjae.com/44/?bmode=view&idx=162654460
    fn saenamteo(&mut self, base: f64, mode: LightMode) {
        let Self { batch, walls, .. } = self;
        let b: &Batch = batch;
        let day = mode == LightMode::Day;
        let angle: f64 = -0.7746;
        let (c, s) = (js::cos(angle), js::sin(angle));
        let point = |x: f64, z: f64, y: f64| v3(-1868. + c * x - s * z, base + y, 4557. + s * x + c * z);
        let part = |x: f64, z: f64, y: f64, w: f64, l: f64, h: f64, col: u32, key: Mat| {
            let p = point(x, z, y);
            b.block(key, p.x, p.y, p.z, w, h, l, col, -angle);
        };
        let slab = |x: f64, z: f64, y: f64, w: f64, l: f64, h: f64, col: u32| part(x, z, y, w, l, h, col, Mat::BASE);
        let (stone, trim, tile) = (0xe4cca7, 0xece0cb, color(0x374145));
        slab(0., 0., 0.6, 46., 29., 7.4, 0x837e79);
        for (i, [w, l, y]) in [[47., 32., 9.], [41., 27., 15.], [14.8, 13., 22.], [12.5, 11., 26.], [10., 9., 30.]].into_iter().enumerate() {
            let height = if i < 3 { 6. } else { 4. };
            let mid = y - height * 0.5;
            slab(0., 0., mid, w - 5., l - 5., height, stone);
            for sign in [-1., 1.] {
                let (glow, key) = if day { (0x343237, Mat::BASE) } else { (0x8b7358, Mat::LIGHT) };
                part(0., sign * (l - 4.9) / 2., mid, w - 6., 0.08, height * 0.38, glow, key);
                slab(sign * (w - 4.9) / 2., 0., mid, 0.08, l - 6., height * 0.38, 0x343237);
                let bays = if i < 2 { 8 } else { 3 };
                for j in 0..=bays {
                    slab((j as f64 / bays as f64 - 0.5) * (w - 6.), sign * (l - 4.8) / 2., mid, 0.46, 0.76, height, trim);
                }
            }
            slab(0., 0., y - 0.34, w - 2., l - 2., 0.36, trim);
            slab(0., 0., y + 1.38, w - 8.4, l - 7.6, 2.98, 0x3f4954);
            for face in 0..4 {
                let count = if i < 2 { 24 } else { 12 };
                let first = walls.next();
                let mut last: Option<Vector3> = None;
                for n in 0..=count {
                    let t = (2 * n) as f64 / count as f64 - 1.;
                    let corner = js::pow(t, 4.);
                    for j in 0..=4 {
                        let depth = j as f64 / 4.;
                        let a = if face == 0 || face == 3 { 1. } else { -1. } * if face % 2 == 1 { t } else { 1. };
                        let e = if face < 2 { 1. } else { -1. } * if face % 2 == 1 { 1. } else { -t };
                        let p = point(
                            a * (w * 0.5 - 4.25 * depth),
                            e * (l * 0.5 - 3.85 * depth),
                            y + 3. * js::pow(depth, 1.6) + corner * (1.1 - depth * 0.7),
                        );
                        let k = walls.next();
                        walls.point(p.x, p.z, p.y, 0.1, 0.1, END, tile, if n % 2 == 1 { 0.82 } else { 1.12 });
                        if k >= first + 5 && j > 0 {
                            walls.indices.extend([k - 6, k - 5, k, k - 6, k, k - 1]);
                        }
                        if j == 0 {
                            if let Some(last) = last {
                                b.rod(Mat::BASE, last, p, 0.14, trim, 0.25);
                            }
                            last = Some(p);
                        }
                    }
                }
            }
        }
        slab(0., 0., 32.86, 2., 2., 0.37, 0x494841);
        slab(0., 0., 34.6, 0.26, 0.28, 3.3, 0xa79873);
        slab(0., 0., 35., 2.2, 0.28, 0.22, 0xa79873);
    }
    /// The bronze curtain wall of 63 Square flares out at the lower floors.
    /// Footprint centre/orientation and the overall height come from the OSM
    /// way. The taper and crowns are approximations based on river views.
    pub fn tower63(&mut self, base: f64, mode: LightMode) {
        self.material = seoul_facade(&self.batch.kit, mode);
        let Self { batch, walls, .. } = self;
        let b: &Batch = batch;
        let color = color(if mode == LightMode::Night { 0xad8054 } else { 0xffb75e });
        let (c, s, x, z) = (js::cos(0.67), js::sin(0.67), -3337., 5122.);
        b.block(Mat::BASE, x, base - 4., z, 64., 11., 45., 0x756754, 0.67);
        b.block(Mat::BASE, x, base + 1.58, z, 66., 0.48, 47., 0xbea684, 0.67);
        for i in 0..60 {
            let n = i as f64;
            let depth = 28. + 15. * js::exp(-n * 0.14);
            let next = 28. + 15. * js::exp(-(n + 1.) * 0.14);
            let y = base + n * 4.1;
            for side in 0..4 {
                let k = walls.next();
                for j in 0..4 {
                    let a = (side + j % 2) % 4;
                    let dx = if a < 2 { 31. } else { -31. };
                    let dz = if a == 0 || a == 3 { 1. } else { -1. } * if j < 2 { depth } else { next } / 2.;
                    let u = (j % 2) as f64 * if side % 2 == 0 { 1. } else { 2.25 };
                    let v = (i + j / 2) as f64 * 0.125;
                    let shade = if side % 2 == 1 { 1.15 } else { 0.82 };
                    walls.point(x + dx * c + dz * s, z - dx * s + dz * c, if j < 2 { y } else { y + 4.1 }, u, v, BRONZE, color, shade);
                }
                walls.indices.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
            }
            b.block(Mat::PAINT, x, y, z, 62.28, 0.34, depth + 0.2, 0x80552a, 0.67);
        }
        for i in -10..=10 {
            for sign in [-1., 1.] {
                let (offset, i) = (sign * 14.11, i as f64);
                b.block(Mat::BASE, x + i * 3. * c + offset * s, base + 151., z - i * 3. * s + offset * c, 0.19, 190., 0.26, 0x977449, 0.67);
            }
        }
        b.block(Mat::STEEL, x, base + 248., z, 60., 4., 27., 0x875728, 0.67);
        b.block(if mode == LightMode::Day { Mat::PAINT } else { Mat::LIGHT }, x, base + 250., z, 61., 0.7, 28., 0xf9a148, 0.67);
        b.block(Mat::STEEL, x, base + 251., z, 38., 2., 21., 0x594231, 0.67);
        for end in [-1., 1.] {
            b.block(Mat::RED, x + end * 16. * c, base + 252., z - end * 16. * s, 0.92, 0.9, 0.92, WHITE, 0.);
        }
    }
    pub fn courtyard(&self, row: &SeoulBlock, land: &dyn Land, clearance: Floor) {
        let SeoulBlock { x, z, w: width, l: length, yaw, h: height, kind, .. } = *row;
        if kind != 1. || height < 18. || width < 21. {
            return;
        }
        let rng = random(x * 12787. + z * 1283.);
        let a = yaw * 0.001;
        let (c, s) = (js::cos(a), js::sin(a));
        for side in [-1., 1.] {
            let offset = (length * 0.5 + 4.8) * side;
            let mut i = 4.;
            while i < width {
                let tx = x + c * (i - width * 0.5) - s * offset;
                let tz = z + s * (i - width * 0.5) + c * offset;
                let y = land.ground(tx, tz);
                if !(clearance(tx, tz, 8., 8., a) > y
                    || land.on_track(tx, tz, 8., 8., a)
                    || self.batch.on_street(tx, tz, 2.)
                    || at_entrance(tx, tz, 1.5))
                {
                    let height = 5. + rng.next() * 5.;
                    tree(&self.batch, tx, y, tz, height, &rng, height, false);
                    // Underplanting is lower and set back towards the plinth.
                    for d in [-1.7, 1.7] {
                        let u = tx + d * c + side * 1.75 * s;
                        let v = tz + d * s - side * 1.75 * c;
                        if !at_entrance(u, v, 1.5) {
                            tree(&self.batch, u, land.ground(u, v), v, 1.55 + rng.next() * 1.6, &rng, 3.6, true);
                        }
                    }
                }
                i += 7. + rng.next() * 6.;
            }
        }
    }
    /// Ichon-ro runs immediately west of the tracks, screened by posts,
    /// steel lower panels and a row of trees behind the wall.
    /// https://map.kakao.com/link/roadview/37.524566,126.957342
    pub fn ichon(&self, land: &dyn Land, clearance: Floor, roads: &Batch, parked: &Batch, park: Park) {
        let b = &self.batch;
        let rng = random(582.);
        let row = |x: f64, z: f64, u: f64, v: f64, barrier: bool| {
            let length = js::hypot(&[u - x, v - z]);
            let (dx, dz) = ((u - x) / length, (v - z) / length);
            let count = (length / 3.5).ceil();
            let step = length / count;
            let angle = js::atan2(dz, dx);
            for i in 0..count as usize {
                let t = i as f64 + 0.5;
                let (mx, mz) = (x + step * dx * t, z + step * dz * t);
                let base = land.ground(mx, mz);
                if clearance(mx, mz, step, 5., angle) > base || land.on_track(mx, mz, step, 5., angle) {
                    continue;
                }
                if barrier {
                    b.block(Mat::CEMENT, mx, base + 1.5, mz, step + 0.04, 6.2, 0.74, 0x929187, -angle);
                    b.block(Mat::BASE, mx, base + 5.8, mz, step, 2.5, 0.22, 0xc9cdcd, -angle);
                    for level in [4.7, 5.1, 6.99] {
                        let tone = if level > 6. { 0x61898e } else { 0x834345 };
                        b.block(Mat::PAINT, mx, base + level, mz, step, 0.24, 0.24, tone, -angle);
                    }
                    b.block(Mat::STEEL, mx - 0.5 * step * dx, base + 5.79, mz - 0.5 * step * dz, 0.15, 2.68, 0.37, 0x52616a, -angle);
                }
                if i % 2 == 1 {
                    continue;
                }
                let tx = mx + if barrier { -dz * 2.2 } else { 0. };
                let tz = mz + if barrier { dx * 2.2 } else { 0. };
                let height = 7.8 + rng.next() * 4.6;
                tree(b, tx, base, tz, height, &rng, height, false);
            }
        };
        row(-1813., 4561., -1896., 4649., true);
        row(-1705., 4589., -1766., 4629., false);
        row(-1805., 4676., -1851., 4714., false);
        row(-1948., 4664., -1995., 4615., false);
        row(-1902., 4640., -1817., 4558., false);
        row(-1967., 4581., -1902., 4648., false);
        row(-1938., 4502., -1873., 4565., false);
        row(-1875., 4598., -1954., 4517., false);
        // Dense riverside willows beside the walking and cycling paths under
        // the north approach. https://map.kakao.com/link/roadview/37.52315,126.95524
        #[rustfmt::skip]
        let bank = [
            [-2184., 4615.], [-2103., 4680.], [-1987., 4713.], [-1939., 4767.],
            [-1902., 4801.], [-1848., 4847.], [-1779., 4872.], [-1709., 4897.],
        ];
        for pair in bank.windows(2) {
            let ([x, z], [u, v]) = (pair[0], pair[1]);
            let span = js::hypot(&[u - x, v - z]);
            let (dx, dz) = ((u - x) / span, (v - z) / span);
            let mut d = 0.;
            while d < span {
                let offset = 4. + rng.next() * 9.;
                let (a, e) = (x + dx * d - dz * offset, z + dz * d + dx * offset);
                let y = land.ground(a, e);
                if !(y < 5.9 || land.water(a, e)) {
                    let covered = clearance(a, e, 12., 12., 0.) != f64::NEG_INFINITY;
                    let height = if covered { 3.2 } else { 5. + rng.next() * 8. };
                    tree(b, a, y, e, height, &rng, height * 1.2, true);
                    tree(b, a + 1., y, e + 1., 2. + rng.next() * 2., &rng, 5., true);
                }
                d += 2.3 + rng.next() * 2.3;
            }
        }
        // Angled parking courts between the Daelim blocks and Ichon-ro.
        for i in 0..38 {
            let (x, z) = (-2009. + i as f64 * 1.95, 4528. + i as f64 * 1.93);
            let y = land.ground(x, z);
            let angle = 0.781;
            b.block(Mat::BASE, x, y - 0.62, z, 2.79, 1.7, 12.8, 0x57585a, -angle);
            for sign in [-1., 1.] {
                let (a, e) = (x - sign * 2.76, z + sign * 2.76);
                if i % 8 == 0 {
                    roads.block(Mat::STEEL, a, y + 3.5, e, 0.12, 6.9, 0.12, 0x808485, 0.);
                    roads.block(Mat::LAMP, a, y + 7., e, 0.35, 0.15, 0.9, 0xffce8d, -angle);
                    continue;
                }
                if rng.next() > 0.7 {
                    continue;
                }
                let col = [0xd6d6d1, 0x334457, 0x99968e, 0x343537, 0xc9cbcb][(rng.next() * 5.).floor() as usize];
                park(parked, a, y + 0.24, e, -angle + if sign < 0. { PI } else { 0. }, col, rng.next() > 0.63);
            }
        }
    }
    pub fn finish(self) -> Model {
        let mut out = Model::default();
        if !self.walls.vertices.is_empty() {
            out.push(self.walls.draw(self.material));
        }
        if !self.contact.vertices.is_empty() {
            out.push(self.contact.draw(contact_material(&self.batch.kit)));
        }
        if let Some(mut fronts) = self.fronts {
            fronts.finish(&self.batch);
        }
        if let Some(mut shops) = self.shops {
            shops.finish(&self.batch);
        }
        out.append(0, self.batch.finish());
        for draw in &mut out.draws {
            draw.layers |= MIRROR_LAYER;
        }
        out
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::model::{Instance, Shape as Form};
    use crate::oracle::{Value, check, course};
    use crate::scene::building_clearance::{fit_building, inside_building};
    use crate::scene::infill::parse_block;
    use crate::scene::land::Surface;
    use crate::scene::road_network::tests::network;
    use crate::scene::shop_map::load_shop_map;
    use crate::scene::stations::town::named_row;
    use crate::scene::seoul_icons::{seoul_icon, tests::whole};
    use crate::scene::seoul_landmarks::{noryangjin_market, on_horizon};

    pub fn rolling(x: f64, z: f64) -> f64 {
        20. + 8. * js::sin(x * 0.011) + 6. * js::cos(z * 0.017)
    }
    fn odd(x: f64, z: f64) -> i32 {
        (x.floor() as i32 ^ z.floor() as i32) & 15
    }
    pub struct Ground;
    impl Surface for Ground {
        fn ground(&self, x: f64, z: f64) -> f64 {
            rolling(x, z)
        }
    }
    impl Land for Ground {
        fn road_base(&self, x: f64, z: f64) -> f64 {
            rolling(x, z) - 1.
        }
        fn on_track(&self, x: f64, z: f64, _: f64, _: f64, _: f64) -> bool {
            odd(x, z) == 3
        }
        fn water(&self, x: f64, z: f64) -> bool {
            odd(x, z) == 7
        }
        fn planting_clear(&self, x: f64, z: f64, w: f64) -> bool {
            js::abs(x * 7.3 + z * 3.1) % 5. > w * 0.4
        }
    }
    pub fn covered(x: f64, z: f64, _: f64, _: f64, _: f64) -> f64 {
        if odd(x, z) & 7 == 5 { 60. } else { f64::NEG_INFINITY }
    }
    pub fn park(b: &Batch, x: f64, y: f64, z: f64, yaw: f64, color: u32, suv: bool) {
        b.block(Mat::PAINT, x, y, z, if suv { 2. } else { 1. }, 1., 4., color, yaw);
    }
    fn rows(list: &Value) -> Vec<SeoulBlock> {
        list.list()
            .iter()
            .map(|r| match r {
                Value::List(v) => {
                    let outline = v.get(9).map(Value::nums);
                    SeoulBlock { outline, ..parse_block(&v[..v.len().min(9)].iter().map(Value::num).collect::<Vec<_>>()) }
                }
                r => parse_block(&r.nums()),
            })
            .collect()
    }
    /// Draws of one shape and material joined, with sorted instances. The
    /// port shares unit shapes the web keeps apart.
    pub fn merged(m: &Model, kit: &Surfaces) -> Value {
        let mut list: Vec<(String, &Draw, Vec<[f32; 15]>)> = vec![];
        for d in &m.draws {
            let Form::Standard(g) = &d.shape else { panic!() };
            let key = format!("{} {} {}", kit.material(d.material).name, g.vertices.len() * 3, g.indices.len());
            let at = list.iter().position(|e| e.0 == key).unwrap_or_else(|| {
                list.push((key, d, vec![]));
                list.len() - 1
            });
            let rows: &[[f32; 15]] = bytemuck::cast_slice::<Instance, _>(&d.instances);
            list[at].2.extend(rows);
        }
        list.sort_by(|a, b| a.0.cmp(&b.0));
        let order = |a: &[f32; 15], b: &[f32; 15]| a.partial_cmp(b).unwrap();
        Value::List(
            list.into_iter()
                .map(|(_, d, mut rows)| {
                    rows.sort_by(order);
                    Value::object([
                        ("geometry", (&d.shape).into()),
                        ("material", kit.material(d.material).name.as_str().into()),
                        ("cast", d.cast_shadow.into()),
                        ("receive", d.receive_shadow.into()),
                        ("layers", d.layers.into()),
                        ("rows", Value::F32(rows.into_iter().flatten().collect())),
                    ])
                })
                .collect(),
        )
    }
    pub fn mode(input: &Value) -> LightMode {
        match input["mode"].text() {
            "day" => LightMode::Day,
            "dusk" => LightMode::Dusk,
            _ => LightMode::Night,
        }
    }
    fn near(streets: &[Vec<f64>], x: f64, z: f64, gap: f64) -> bool {
        // As `onStreet`, including the 40 m bins it looks into.
        let bin = |v: f64| (v / 40.).floor();
        streets.iter().any(|s| {
            let (a, b, c, d, w) = (s[0], s[1], s[2], s[3], s[4]);
            let r = w * 0.5 + 5.;
            let inside = |p: f64, a: f64, b: f64| bin(a.min(b) - r) <= bin(p) && bin(p) <= bin(a.max(b) + r);
            let (dx, dz) = (c - a, d - b);
            let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
            let (px, pz) = (x - a - t * dx, z - b - t * dz);
            inside(x, a, c) && inside(z, b, d) && px * px + pz * pz < (w * 0.5 + gap) * (w * 0.5 + gap)
        })
    }
    fn blocks(input: &Value, course: &Arc<Course>, kit: &Arc<Surfaces>) -> SeoulBlocks {
        let mut b = SeoulBlocks::new(course, kit, "시험");
        let streets: Vec<Vec<f64>> = input["streets"].list().iter().map(Value::nums).collect();
        b.batch.streets = Some(Arc::new(move |x, z, gap| near(&streets, x, z, gap)));
        b
    }

    #[test]
    fn same_as_web() {
        const NO: f64 = f64::NEG_INFINITY;
        check("scene/buildings", |case, input| match case {
            "heights" => Value::F64(rows(input).iter().map(seoul_building_height).collect()),
            "rules" => Value::List(
                rows(input).iter().map(|r| [seoul_icon(r.x, r.z, false), seoul_icon(r.x, r.z, true), on_horizon(r.x, r.z, r.h)].into()).collect(),
            ),
            "fitted" => {
                let roads = network();
                let fitted = |r: SeoulBlock| {
                    let outline = fit_building(&r, &roads);
                    let f = SeoulBlock { outline: outline.clone().or(r.outline.clone()), ..r };
                    let inside = inside_building(&f, r.x + r.w * 0.4, r.z - r.l * 0.3);
                    Value::List(vec![outline.into(), inside.into()])
                };
                Value::List(rows(input).into_iter().map(fitted).collect())
            }
            "icons" => whole(&rolling),
            "townHeights" => {
                let height = |mut r: SeoulBlock| {
                    named_row(&mut r);
                    r.h
                };
                Value::F64(rows(input).into_iter().map(height).collect())
            }
            "roofs" => Value::F64(
                rows(input)
                    .iter()
                    .flat_map(|r| {
                        let at = |i: i32| seoul_roof_height(r, r.x + (i % 15 - 7) as f64 * 9.1, r.z + (i / 15 - 7) as f64 * 9.1);
                        (0..225).map(at).collect::<Vec<_>>()
                    })
                    .collect(),
            ),
            "street" | "streetBack" | "streetNine" => {
                let (course, kit) = (course(input), Surfaces::open());
                load_seoul_trees(&kit);
                let b = blocks(input, &course, &kit);
                b.dangsan_street(&Ground);
                merged(&b.finish(), &kit)
            }
            "stationDay" | "stationNight" | "townDay" | "townNight" => {
                let (course, kit, mode) = (course(input), Surfaces::open(), mode(input));
                load_seoul_trees(&kit);
                load_shop_map(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul-shops.bin")).unwrap()).unwrap();
                let mut b = blocks(input, &course, &kit);
                for (i, r) in rows(&input["rows"]).iter().enumerate() {
                    let y = rolling(r.x, r.z);
                    if i % 5 == 4 {
                        b.building(r, y, mode, None, NO);
                    } else {
                        b.building(r, y, mode, Some(&Ground), NO);
                        b.courtyard(r, &Ground, &covered);
                    }
                }
                merged(&b.finish(), &kit)
            }
            "facades" => {
                let kit = Surfaces::open();
                let modes = [LightMode::Day, LightMode::Dusk, LightMode::Night];
                Value::List(modes.map(|m| (&*kit.material(seoul_facade(&kit, m))).into()).to_vec())
            }
            _ => {
                let (course, kit, mode) = (course(input), Surfaces::open(), mode(input));
                load_seoul_trees(&kit);
                load_shop_map(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul-shops.bin")).unwrap()).unwrap();
                let mut b = blocks(input, &course, &kit);
                if case.starts_with("marks") {
                    let (roads, parked) = (blocks(input, &course, &kit), blocks(input, &course, &kit));
                    for r in rows(&input["rows"]) {
                        b.building(&r, 12., mode, Some(&Ground), NO);
                    }
                    b.tower63(11.5, mode);
                    noryangjin_market(&b.batch, 9.5, mode);
                    b.ichon(&Ground, &covered, &roads.batch, &parked.batch, &park);
                    return Value::List([b, roads, parked].map(|x| merged(&x.finish(), &kit)).to_vec());
                }
                for (i, r) in rows(&input["rows"]).iter().enumerate() {
                    let y = rolling(r.x, r.z);
                    if i % 4 == 3 {
                        b.building(r, y, mode, None, NO);
                    } else {
                        b.building(r, y, mode, Some(&Ground), if i % 7 == 0 { y - 3. } else { NO });
                        b.courtyard(r, &Ground, &covered);
                    }
                }
                merged(&b.finish(), &kit)
            }
        });
    }
    #[test]
    fn sheets_equal_the_web() {
        let web = seoul_canvas::trace::Web::run("buildings");
        web.check("facades.0", |p, w, h| paint(p, &Pen::new(w, h)));
        web.check("facades.2", |p, w, h| paint(&Pen::new(w, h), p));
        web.check("market.0", crate::scene::seoul_landmarks::draw_market_sign);
    }
}
