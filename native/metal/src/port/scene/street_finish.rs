//! `src/scene/street-finish.ts`.
use super::bus_shelter::draw_stop;
use super::cheongdam::cheongdam_lighting;
use super::geometry::{random, Batch, OnStreet};
use super::korean_stalls::{COUNTERS, counter_glow};
use super::road_grade::{Cell, Road, RoadNetwork};
use super::road_network::{bins, slot};
use super::road_signs::draw_road_sign;
use super::sign_sizes::{OVERHEAD, SPEED, name_plate};
use crate::canvas::{canvas_map, css, guarded, Align, Font, Gradient, Pen, Stack};
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::{mat, Blending, Mat, Material, Program, Surfaces, WEB_LOOK};
use crate::model::{Model, SceneSink};
use crate::scene::materials::LightMode;
use crate::seoul::environment::Weather;
use crate::texture::{Filter, Format, Texture};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex};

static DECAL: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(PlaneGeometry(&[1., 1.]).bound()));
pub static MARKING: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(PlaneGeometry(&[1., 1.]).rotate_x(-PI / 2.).bound()));
pub const POOLS: Mat = mat("Street lighting");
/// 자동차 전조등이 길에 만드는 불빛. 가로등과 켜지는 때가 다르다.
pub const HEADLAMPS: Mat = mat("Headlamp pools");
pub const PANELS: Mat = mat("Street signage");
pub const LED: Mat = mat("Street LEDs");
pub const ASPHALT: Mat = mat("Street paving");
pub const SIDEWALK: Mat = mat("Sidewalk pavers");
pub const PAINTED: Mat = mat("Street markings");
// Also allow a strip of incoming cells while old stop and road signs retire.
const COLUMNS: usize = 8;
const ROWS: usize = 20;

/// Pool labels across streamed tiles. Store the atlas origin in the
/// instance colour instead of constructing a separate material, texture and
/// draw per sign. One sheet belongs to a set of surfaces (`kit.memo`).
pub struct SignSheet {
    texture: u64,
    slots: Mutex<Slots>,
}
struct Slots {
    used: HashMap<String, Slot>,
    free: Vec<usize>,
    /// Labels written since the last `upload`.
    fresh: Vec<(usize, String)>,
}
struct Slot {
    n: usize,
    refs: usize,
}
impl SignSheet {
    pub fn of(kit: &Surfaces) -> Arc<Self> {
        kit.memo.get(|| {
            let sheet = Arc::new(canvas_map((COLUMNS * 256) as f64, (ROWS * 64) as f64, |_, _, _| {}));
            let texture = sheet.id;
            let material = Material {
                map: Some(sheet.clone()),
                roughness: 0.52,
                emissive_map: Some(sheet),
                emissive: rgb(1., 1., 1.),
                emissive_intensity: 0.12,
                alpha_test: 0.46,
                ..Material::standard()
            };
            kit.set("Street signage", material.with_program(Program("Street signage"), vec![]));
            let slots = Slots { used: HashMap::new(), free: (0..COLUMNS * ROWS).rev().collect(), fresh: vec![] };
            Self { texture, slots: Mutex::new(slots) }
        })
    }
    fn acquire(&self, key: &str) -> Option<usize> {
        let mut slots = self.slots.lock().unwrap();
        if let Some(old) = slots.used.get_mut(key) {
            old.refs += 1;
            return Some(old.n);
        }
        let n = slots.free.pop()?;
        slots.used.insert(key.into(), Slot { n, refs: 1 });
        slots.fresh.push((n, key.into()));
        Some(n)
    }
    fn release(&self, key: &str) {
        let mut slots = self.slots.lock().unwrap();
        let Some(slot) = slots.used.get_mut(key) else { return };
        slot.refs -= 1;
        if slot.refs == 0 {
            let n = slot.n;
            slots.used.remove(key);
            slots.free.push(n);
        }
    }
    /// What is written in the place an instance colour points to.
    #[cfg(test)]
    pub fn label(&self, [u, v, _]: [f32; 3]) -> String {
        let n = (u * COLUMNS as f32).round() as usize + ((1. - v) * ROWS as f32 - 1.).round() as usize * COLUMNS;
        let slots = self.slots.lock().unwrap();
        slots.used.iter().find(|s| s.1.n == n).expect("a sign without its label").0.clone()
    }
    /// Draw the labels added since the last call and copy them into the
    /// sheet. Call once a frame, after the new tiles are handed over.
    pub fn upload(&self, sink: &mut dyn SceneSink) {
        let fresh = std::mem::take(&mut self.slots.lock().unwrap().fresh);
        for (n, key) in fresh {
            let pen = Pen::new(256., 64.);
            guarded(|| draw_label(&pen, &key));
            let place = [(n % COLUMNS * 256) as u32, (n / COLUMNS * 64) as u32, 256, 64];
            sink.write_texture(self.texture, place, &pen.finish().pixels);
        }
    }
}
const SEOUL: Stack = &["Seoul", "sans-serif"];
/// One label, 256 by 64.
pub fn draw_label(c: &Pen, key: &str) {
    let mut parts = key.split('|');
    let (kind, name) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    c.set_text_align(Align::Center);
    let text = |value: &str, x: f64, y: f64, size: f64, width: f64| {
        c.set_font(Font::new(SEOUL, 700, size));
        c.fill_text(value, x, y, width);
    };
    match kind {
        "stop" => draw_stop(c, key),
        "limit" | "bus" => {
            c.clear_rect(0., 0., 256., 64.);
            c.set_fill_style(css("#f1f0e5"));
            if kind == "limit" {
                // 별표 6의 517: 테두리 없는 숫자. 원은 보호구역과 주거지역에 쓴다.
                c.save();
                c.translate(128., 0.);
                c.scale(3., 1.);
                text(name, 0., 55., 64., 80.);
                c.restore();
            } else {
                text("버스전용", 128., 51., 49., 225.);
            }
        }
        _ => draw_road_sign(c, key),
    }
}

/// The labels one tile uses. They are released when it is dropped.
///
/// Tiles are built on worker threads in no fixed order. So a tile only notes
/// its labels, and `claim` finds them a place on the sheet once the tile is
/// handed over, which happens in the order of the web.
pub struct StreetSigns {
    sheet: Arc<SignSheet>,
    /// In the order of first use.
    used: Mutex<Vec<String>>,
    claimed: bool,
}
/// Marks a sign without a place: green, with the number of its label in red.
const UNPLACED: f64 = -1.;
impl StreetSigns {
    pub fn new(kit: &Surfaces) -> Self {
        Self { sheet: SignSheet::of(kit), used: Mutex::default(), claimed: false }
    }
    fn color(&self, key: &str) -> Color {
        let mut used = self.used.lock().unwrap();
        let n = used.iter().position(|k| k == key).unwrap_or_else(|| {
            used.push(key.into());
            used.len() - 1
        });
        rgb(n as f64, UNPLACED, 1.)
    }
    /// Give the signs on these models their places. Once, before they are shown.
    pub fn claim<'a>(&mut self, models: impl IntoIterator<Item = &'a mut Model>) {
        assert!(!std::mem::replace(&mut self.claimed, true), "the signs have their places");
        let place = |n: usize| {
            let (column, row) = ((n % COLUMNS) as f64, (n / COLUMNS) as f64);
            [column / COLUMNS as f64, 1. - (1. + row) / ROWS as f64, 1.].map(|v| v as f32)
        };
        let places: Vec<_> = self.used.get_mut().unwrap().iter().map(|k| self.sheet.acquire(k).map(place)).collect();
        for d in models.into_iter().flat_map(|m| &mut m.draws).filter(|d| d.material == PANELS) {
            for i in d.instances.iter_mut().filter(|i| i.color[1] == UNPLACED as f32) {
                match places[i.color[0] as usize] {
                    Some(color) => i.color = color,
                    // The sheet is full.
                    None => i.columns = [[0.; 3]; 4],
                }
            }
        }
    }
    pub fn surface(&self, b: &Batch, key: &str, mat: &Matrix4) {
        b.add(&MARKING, PANELS, mat, self.color(key));
    }
    /// 판 없이 글과 그림만 한 면.
    pub fn face(&self, b: &Batch, key: &str, p: Vector3, yaw: f64, w: f64, h: f64) {
        let mut mat = *Matrix4::new().make_rotation_y(yaw);
        mat.scale(v3(w, h, 1.));
        mat.set_position(p.x, p.y, p.z);
        b.add(&DECAL, PANELS, &mat, self.color(key));
    }
    pub fn post(&self, b: &Batch, key: &str, p: Vector3, yaw: f64, w: f64, h: f64) {
        let color = self.color(key);
        let mut mat = *Matrix4::new().make_rotation_y(yaw);
        mat.scale(v3(w, h, 1.));
        if key.starts_with("speed|") {
            let offset = *v3(js::sin(yaw), 0., js::cos(yaw)).multiply_scalar(0.04);
            b.rod(Mat::BASE, *p.clone().sub(offset), *p.clone().add(offset), w * 0.495, 0x61686a, 0.);
        } else {
            b.block(Mat::BASE, p.x, p.y, p.z, w + 0.045, h + 0.04, 0.085, 0x61686a, yaw);
        }
        mat.set_position(p.x + 0.049 * js::sin(yaw), p.y, p.z + 0.049 * js::cos(yaw));
        b.add(&DECAL, PANELS, &mat, color);
    }
}
impl Drop for StreetSigns {
    fn drop(&mut self) {
        // Nothing was taken for a tile that is dropped before it is shown.
        if self.claimed {
            self.used.get_mut().unwrap().iter().for_each(|key| self.sheet.release(key));
        }
    }
}

const WEAR_SIZE: usize = 512;

/// One repeating data map shared by asphalt, stripes and crossing symbols.
/// R aggregate, G stains, B paint adhesion, A sealed cracks. All layers use
/// map metres so a lane stripe and the road under it agree at every seam.
pub fn road_wear_map() -> Texture {
    const SIZE: usize = WEAR_SIZE;
    let mut data = vec![0u8; SIZE * SIZE * 4];
    let rng = random(139001.);
    let layer = |scale: usize| {
        let n = SIZE / scale;
        let grid: Vec<f32> = (0..n * n).map(|_| rng.next() as f32).collect();
        let scale = scale as f64;
        move |x: usize, z: usize| {
            let (u, v) = (x as f64 / scale, z as f64 / scale);
            let (i, j) = (u as usize, v as usize);
            let (a, b) = ((i + 1) % n, (j + 1) % n);
            let g = |j: usize, i: usize| grid[j * n + i] as f64;
            let (fi, fj) = (i as f64, j as f64);
            let lo = g(j, i) * (1. - u + fi) + g(j, a) * (u - fi);
            let hi = g(b, i) * (1. - u + fi) + g(b, a) * (u - fi);
            lo * (1. - v + fj) + hi * (v - fj)
        }
    };
    let (broad, patch, chips, coarse) = (layer(128), layer(32), layer(8), layer(2));
    for z in 0..SIZE {
        for x in 0..SIZE {
            let k = (z * SIZE + x) * 4;
            let (stone, spot) = (coarse(x, z), chips(x, z));
            data[k] = (255. * (rng.next() * 0.67 + stone * 0.33)) as u8;
            data[k + 1] = (255. * (broad(x, z) * 0.5 + patch(x, z) * 0.32 + spot * 0.18)) as u8;
            data[k + 2] = (255. * (rng.next() * 0.36 + spot * 0.3 + stone * 0.34)) as u8;
        }
    }
    fn tar(data: &mut [u8], rng: &super::geometry::Random, at: (f64, f64), direction: f64, length: f64, radius: f64) {
        let ((mut x, mut z), mut direction) = (at, direction);
        let mut i = 0;
        while (i as f64) < length {
            let a = direction + (rng.next() - 0.5) * 0.98;
            x += js::cos(a);
            z += js::sin(a);
            let w = radius * (0.84 + 0.32 * rng.next());
            let mut j = (z - w).floor();
            while j <= z + w + 1. {
                let mut u = (x - w).floor();
                while u <= x + w + 1. {
                    let wrap = |v: f64| (v as i64).rem_euclid(SIZE as i64) as usize;
                    let k = (wrap(j) * SIZE + wrap(u)) * 4 + 3;
                    let strength = js::min(1., js::max(0., w + 0.51 - js::hypot(&[x - u, z - j])));
                    data[k] = js::max(data[k] as f64, strength * 255.) as u8;
                    u += 1.;
                }
                j += 1.;
            }
            if i % 13 == 0 {
                direction += (rng.next() - 0.5) * 0.82;
            }
            if radius > 0.92 && rng.next() < 0.024 {
                tar(data, rng, (x, z), direction + 1.13, 13. + rng.next() * 37., 0.56);
            }
            i += 1;
        }
    }
    for _ in 0..14 {
        let size = SIZE as f64;
        let at = (rng.next() * size, rng.next() * size);
        let direction = rng.next() * PI * 2.;
        let length = 32. + rng.next() * 117.;
        tar(&mut data, &rng, at, direction, length, 0.48 + rng.next() * 1.05);
    }
    Texture {
        min: Filter::LinearMipLinear,
        mag: Filter::Linear,
        mipmaps: true,
        anisotropy: 4.,
        ..Texture::pixels(data, SIZE as u32, SIZE as u32, Format::Rgba8).repeating()
    }
}

/// `roadRain` is (rain, brightness of the sky) and follows `street_lighting`.
pub fn road_materials(kit: &Surfaces) {
    let map = Arc::new(road_wear_map());
    for (name, roughness) in [("Street paving", 0.84), ("Street markings", 0.66)] {
        let material = Material { map: Some(map.clone()), roughness, ..Material::standard() };
        kit.set(name, material.with_program(Program(name), vec![("roadRain", v2(0., 0.).into())]));
    }
}

/// Central differences on the repeating 7.68 m tile. A provisional 3 mm
/// peak-to-valley relief puts the smooth sealed seams at the low end.
/// Dirt (G) and paint adhesion (B) have no height. Each slope is at most
/// 3 mm / 30 mm before averaging the four source texels and scaling.
fn asphalt_slope(wear: &[u8], x: usize, z: usize) -> [f64; 2] {
    const STEP: f64 = 7.68 / WEAR_SIZE as f64;
    let height = |x: usize, z: usize| {
        let i = 4 * (z * WEAR_SIZE + x);
        let aggregate = f64::from(wear[i]) / 255.;
        let seal = f64::from(wear[i + 3]) / 255.;
        0.003 * aggregate * (1. - seal)
    };
    let prev = |i: usize| (i + WEAR_SIZE - 1) % WEAR_SIZE;
    let next = |i: usize| (i + 1) % WEAR_SIZE;
    [
        (height(next(x), z) - height(prev(x), z)) / (2. * STEP),
        (height(x, next(z)) - height(x, prev(z))) / (2. * STEP),
    ]
}

/// The dry shader already adds aggregate contrast, and rain blends toward
/// its own puddle value. Smooth only the sealed cores of the same cracks
/// as the normal map. Leave exposed aggregate at its original roughness.
fn asphalt_roughness(wear: &[u8], x: usize, z: usize) -> f64 {
    let seal = f64::from(wear[4 * (z * WEAR_SIZE + x) + 3]) / 255.;
    1. - 0.024 * seal * seal
}

/// Renderer opt-in on the material read for a draw, including value updates.
/// Only call when vNormalMapUv, vRoughnessMapUv and the tangent frame use
/// world XZ / 7.68, side and underside fragments skip both maps, and quality
/// allows the pair. Reload the binding when that choice changes.
/// Keep the registered source unchanged: Town ground and Town cover copy it.
pub fn asphalt_with_world_maps(kit: &Surfaces, mut source: Arc<Material>) -> Arc<Material> {
    use crate::scene::materials::maps;
    use crate::texture::Image;

    if source.name != "Street paving"
        || source.program != Some(Program("Street paving"))
        || source.vertex_colors
        || source.normal_map.is_some()
        || source.roughness_map.is_some()
        || source.bump_map.is_some()
    {
        return source;
    }
    let Some(map) = source.map.as_deref() else { return source };
    let Image::Pixels { format: Format::Rgba8, width, height, data } = &map.image else { return source };
    let size = WEAR_SIZE as u32;
    if (*width, *height) != (size, size) || data.len() != 4 * WEAR_SIZE * WEAR_SIZE {
        return source;
    }

    // Replace the pair together when the shared wear map changes.
    struct Asphalt {
        wear: u64,
        normal: Arc<Texture>,
        roughness: Arc<Texture>,
    }
    let mut saved = kit.memo.peek(Mutex::<Option<Asphalt>>::default).lock().unwrap();
    if saved.as_ref().is_some_and(|pair| pair.wear != map.id) {
        *saved = None;
    }
    let pair = saved.get_or_insert_with(|| {
        let pixel = |t: f64| (t * WEAR_SIZE as f64) as usize;
        Asphalt {
            wear: map.id,
            normal: maps::normal(map, size / 2, size / 2, |u, v| asphalt_slope(data, pixel(u), pixel(v))),
            roughness: maps::roughness(map, size / 2, size / 2, |u, v| asphalt_roughness(data, pixel(u), pixel(v))),
        }
    });
    let paving = Arc::make_mut(&mut source);
    paving.normal_map = Some(pair.normal.clone());
    paving.normal_scale = v2(0.6, 0.6);
    paving.roughness_map = Some(pair.roughness.clone());
    source
}

fn draw_pavers(c: &Pen, _: f64, _: f64) {
    let rng = random(37001.);
    c.set_fill_style(css("#565458"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..16 {
        for j in 0..8 {
            let tone = if i == 0 || i == 15 { "#7a7b75" } else { ["#adaba5", "#aeaca6", "#a4a29d", "#b9b5af"][(rng.next() * 4.) as usize] };
            let (x, y) = (i as f64 * 32., j as f64 * 64.);
            c.set_fill_style(css(tone));
            c.fill_rect(x, y, 31., 63.);
            c.set_fill_style(css("#faf5e720"));
            c.fill_rect(x, y, 1., 63.);
        }
    }
    let mut pixels = c.read(0, 0, 512, 512);
    for p in pixels.chunks_exact_mut(4) {
        let n = (rng.next() + rng.next() - 1.) * 11.;
        for v in &mut p[..3] {
            // Uint8ClampedArray rounds halves to even.
            *v = (*v as f64 + n).clamp(0., 255.).round_ties_even() as u8;
        }
    }
    c.write_pixels(&pixels, 0, 0, 512);
}
fn draw_pool(c: &Pen, _: f64, _: f64) {
    let g = Gradient::radial(64., 64., 0., 64., 64., 64.);
    let g = g.stop(0., css("#fff3dd")).stop(0.48, css("#ffeac184")).stop(1., css("#f1d69f00"));
    c.set_fill_style(g);
    c.fill_rect(0., 0., 128., 128.);
}
pub fn street_materials(kit: &Surfaces) {
    struct Ready;
    kit.memo.get(|| {
        road_materials(kit);
        let pavers = canvas_map(512., 512., draw_pavers);
        let tile = Material { map: Some(Arc::new(pavers.repeating())), roughness: 0.89, ..Material::standard() };
        kit.set("Sidewalk pavers", tile.with_program(Program("Sidewalk pavers"), vec![]));
        let map = canvas_map(128., 128., draw_pool);
        let pool = Material {
            map: Some(Arc::new(map)),
            transparent: true,
            opacity: 0.,
            blending: Blending::Additive,
            depth_write: false,
            ..Material::basic()
        };
        kit.set("Headlamp pools", pool.clone());
        // 켜지는 동안만 등마다 밝기가 다르다(`evening_lights`).
        let lamp = |m: Material| if WEB_LOOK { m } else { m.with_program(Program("seoul-street-lamp"), vec![("lampTurn", vec![1.; 3].into())]) };
        kit.set("Street lighting", lamp(pool));
        kit.set("Street LEDs", lamp(Material { color: color(0xbfc3c0), ..Material::basic() }));
        if !WEB_LOOK {
            // Before any stall is built, so that `street_lighting` finds it.
            counter_glow(kit);
        }
        Ready
    });
}
/// What the sheet of the street signs gives off. The plates only return light,
/// and no lamp of the street reaches them in the scene, so after dark this
/// stands for what falls on them: half of what `POOLS` adds to pavers that
/// return four tenths, est. Headlamps of the train come on top of it.
pub(super) fn sign_glow(mode: LightMode, web: bool) -> f64 {
    match mode {
        LightMode::Night if web => 0.38,
        LightMode::Dusk if web => 0.26,
        LightMode::Night => 0.12,
        LightMode::Dusk => 0.11,
        LightMode::Day => 0.096,
    }
}
/// How bright the sky is that wet roads mirror.
pub fn road_sky(mode: LightMode) -> f64 {
    match mode {
        LightMode::Night => 0.109,
        LightMode::Dusk => 0.38,
        LightMode::Day => 1.,
    }
}
pub fn wet_roads(kit: &Surfaces, rain: f64, sky: f64) {
    for key in [ASPHALT, PAINTED].into_iter().chain(super::town::SURFACES) {
        // 같은 값은 다시 쓰지 않는다.
        if kit.has(key) && !kit.material(key).params.contains(&("roadRain", v2(rain, sky).into())) {
            kit.edit(key, false, |m| m.set_param("roadRain", v2(rain, sky)));
        }
    }
}
/// 켜진 가로등의 밝기. 저녁에 켜지므로 낮의 값은 쓰이지 않는다.
pub fn lamp_level(mode: LightMode) -> f64 {
    if mode == LightMode::Night { 2.91 } else { 1.42 }
}
/// 꺼진 등의 갓. 빛을 받지 않는 재질이라 해가 낮으면 스스로 어두워져야 한다. 저녁의 값은 추정이다.
pub fn lamp_off(mode: LightMode) -> f64 {
    if mode == LightMode::Day { 0.6 } else { 0.28 }
}
/// How strong the light on the ground is.
pub fn pool_level(mode: LightMode) -> f64 {
    if mode == LightMode::Night { 0.106 } else { 0.047 }
}
/// `rain` is 1 at the usual strength and 2 at the most.
pub fn street_lighting(kit: &Surfaces, mode: LightMode, rain: f64) {
    wet_roads(kit, rain, road_sky(mode));
    if kit.has(LED) {
        let k = if mode == LightMode::Day { lamp_off(mode) } else { lamp_level(mode) };
        kit.edit(LED, false, |m| m.color = rgb(k, k, k));
    }
    for key in [POOLS, HEADLAMPS] {
        if kit.has(key) {
            kit.edit(key, false, |m| {
                m.visible = mode != LightMode::Day;
                m.opacity = pool_level(mode) * (1. + 0.32 * rain.min(1.));
            });
        }
    }
    if !WEB_LOOK && kit.has(COUNTERS) {
        kit.edit(COUNTERS, false, |m| m.visible = mode != LightMode::Day);
    }
    if kit.has(PANELS) {
        kit.edit(PANELS, false, |m| m.emissive_intensity = sign_glow(mode, WEB_LOOK));
    }
    cheongdam_lighting(kit);
    super::stair_pit::stairwell_lighting(kit, super::stair_pit::stairwell_level(mode));
}
/// The light of lamps on the ground. The material belongs to the route's surface kit.
pub fn road_light_material(kit: &Surfaces) -> Mat {
    street_materials(kit);
    POOLS
}
/// Headlamp pools share the radial falloff of the street luminaires, but
/// burn from the evening on, whether or not those are lit yet.
pub fn headlamp_material(kit: &Surfaces) -> Mat {
    street_materials(kit);
    HEADLAMPS
}
/// Web defaults: width 10, length 14.
pub fn lamp_pool(b: &Batch, at: Vector3, rotation: Quaternion, width: f64, length: f64) {
    b.add(&MARKING, POOLS, Matrix4::new().compose(at, rotation, v3(width, 1., length)), 0xffffff);
}

/// Whether the lamps of bus shelters, stalls, cabs, yards, sheds and bridges burn with the
/// street lamps. With `false` they look as before: some shine at any hour, some never.
pub const AFTER_DARK: bool = true;
/// Whether the lamps of alleys and of bus shelters light the ground below them.
pub const LIT_GROUND: bool = true;
/// The material of a lamp that burns after dark only, with the street lamps.
/// `always` shines at any hour, as on the web and where there are no streets.
pub fn after_dark(kit: &Surfaces, always: Mat) -> Mat {
    lamp_key(AFTER_DARK, kit, always)
}
fn lamp_key(on: bool, kit: &Surfaces, always: Mat) -> Mat {
    if on && !WEB_LOOK && kit.has(LED) { LED } else { always }
}

/// How high the pool of a street lamp lies over the road. The walk beside the
/// road is 0.135 m higher and its guide tiles reach 0.170 m, so a pool on the
/// road would leave the walk dark (#29581, #25076). An express way has none.
fn pool_height(express: bool, web: bool) -> f64 {
    if express || web { 0.079 } else { 0.175 }
}

pub struct LampSite<'a> {
    pub at: &'a dyn Fn(f64, f64, f64) -> Vector3,
    pub rot: Quaternion,
    pub t: f64,
    pub edge: f64,
    pub outside: f64,
    pub width: f64,
    pub yaw: f64,
    pub road_name: &'a str,
    pub english: &'a str,
    pub at_crossing: bool,
    pub speed: f64,
    pub express: bool,
    /// 앞 교차로에 거는 도로명표지의 내용. `road_signs::junction_sign`이 짓는다.
    pub overhead: Option<&'a str>,
    /// 길 바깥이 바로 선로라, 바닥의 불빛이 길을 벗어나면 레일 위에 뜬다.
    pub by_rails: bool,
    /// 바닥의 불빛이 길 바깥으로 나갈 수 있는 곳. 등에서 차도 쪽으로 잰다. 그 밖은 지하 출구의 계단 구멍이다.
    pub lit_from: f64,
}
/// Integrated triangular street-light arm and separate pedestrian-side tray.
/// https://news.seoul.go.kr/gov/archives/539324
/// Seoul public design certification 945. Dimensions and siting are estimates.
pub fn street_lamp(b: &Batch, signs: &StreetSigns, site: &LampSite) {
    let &LampSite { at, rot, t, edge, outside, width, yaw, road_name, english, at_crossing, speed, express, overhead, by_rails, lit_from } = site;
    super::props::street_sites::at_lamp(b, site);
    let main = express || width >= 12.;
    let top = at_crossing && width >= 10.;
    let h = if express {
        9.35
    } else if main || top {
        8.64
    } else {
        6.98
    };
    let steel = if main { 0x697278 } else { 0x939795 };
    let point = |offset: f64, y: f64| at(t, outside - offset, y);
    let arm = |a: f64, y: f64, q: f64, h: f64, r: f64| b.rod(Mat::BASE, point(a, y), point(q, h), r, steel, r * 2.);
    let reach = outside - edge + if main { 1.79 } else { 1.16 };
    let block = |q: f64, y: f64, w: f64, height: f64, d: f64, color: u32, key: Mat| {
        let p = point(q, y);
        b.block(key, p.x, p.y, p.z, w, height, d, color, yaw);
    };
    let foot = if express { 0.84 } else { 0.09 };
    b.rod(Mat::BASE, point(0., foot), point(0., 1.12), 0.161, 0x465059, 0.);
    b.rod(Mat::BASE, point(0., 1.12), point(0., h), 0.092, steel, 0.);
    block(0., foot + 0.068, 0.37, 0.14, 0.37, 0x555a5d, Mat::BASE);
    block(0., 1.09, 0.237, 0.084, 0.237, 0xa7aeb0, Mat::BASE);
    // A strut ties the upper end of the pole to the cut-off lamp bracket.
    arm(0., h - 0.58, reach - 0.31, h - 0.78, 0.058);
    arm(0., h - 0.045, reach * 0.65, h - 0.71, 0.038);
    let tray = |q: f64, y: f64, w: f64| {
        block(q, y, w, 0.154, w * 0.433, 0x3b464e, Mat::BASE);
        block(q, y - 0.09, w * 0.83, 0.053, w * 0.352, 0xfff4db, LED);
    };
    tray(reach, h - 0.78, 0.94);
    if main && !express {
        arm(0., 4.84, -1.15, 5.07, 0.05);
        tray(-1.22, 5.07, 0.63);
    }
    let (near, far) = (js::max(lit_from, if by_rails { 0. } else { reach - 5. }), reach + 5.);
    lamp_pool(b, point((near + far) / 2., pool_height(express, WEB_LOOK)), rot, far - near, 14.);
    // 도로명판은 앞뒤 양쪽에서 읽는다. 매다는 팔은 판의 위에 둔다.
    let hang = |key: &str, near: f64, y: f64, w: f64, h: f64, thick: f64, both: bool| {
        let bar = y + h / 2. + 0.05;
        arm(0., bar, near + w, bar, if thick > 0.05 { 0.06 } else { 0.022 });
        let p = point(near + w / 2., y);
        b.block(Mat::BASE, p.x, p.y, p.z, w - 0.03, h - 0.03, thick, 0x8b9092, yaw);
        for turn in if both { &[PI, 0.][..] } else { &[PI] } {
            let turn = yaw + turn;
            let face = v3(p.x + thick * 0.52 * js::sin(turn), p.y, p.z + thick * 0.52 * js::cos(turn));
            signs.face(b, key, face, turn, w, h);
        }
    };
    if !road_name.is_empty() {
        let plate = name_plate(road_name, english, width);
        let key = format!("plate|{road_name}|{english}|{}", js::round(plate.width / plate.height * 100.));
        hang(&key, 0.16, plate.middle(), plate.width, plate.height, 0.03, true);
    }
    if let Some(key) = overhead {
        hang(key, js::max(outside - edge, 0.) + 0.3, OVERHEAD.middle(), OVERHEAD.width, OVERHEAD.height, 0.09, false);
    }
    if speed != 0. {
        signs.post(b, &format!("speed|{}", js::string(speed)), at(t - 0.12, outside, SPEED.middle()), yaw + PI, SPEED.width, SPEED.height);
    }
}

/// The streets roadside planting, lamps and building entrances must keep
/// clear of: those of the tiles on screen. The web fills its index tile by
/// tile, so a tile built earlier does not see its later neighbours. List the
/// tiles present at that moment, the one being built included, to get the
/// same result on any thread.
#[derive(Clone)]
pub struct Streets {
    pub roads: Arc<RoadNetwork>,
    pub tiles: Arc<HashSet<Cell>>,
}
impl Streets {
    /// For `Batch::streets`.
    pub fn check(&self) -> OnStreet {
        let streets = self.clone();
        Arc::new(move |x, z, gap| streets.contains(x, z, gap))
    }
    pub fn contains(&self, x: f64, z: f64, gap: f64) -> bool {
        // Roads belong to the tile of their midpoint. Half a segment, half
        // the width and one 40 m bin stay well below this reach.
        const REACH: f64 = 110.;
        let cell = |v: f64| (v / 250.).floor() as i32;
        let at = [slot(x), slot(z)];
        for i in cell(x - REACH)..=cell(x + REACH) {
            for j in cell(z - REACH)..=cell(z + REACH) {
                if self.tiles.contains(&(i, j)) && self.roads.near((i, j)).iter().any(|n| n.holds(at) && covers(&self.roads[n.id], x, z, gap)) {
                    return true;
                }
            }
        }
        false
    }
}
fn covers(road: &Road, x: f64, z: f64, gap: f64) -> bool {
    let &Road { x: a, z: b, u: c, v: d, width: w, .. } = road;
    let (dx, dz) = (c - a, d - b);
    let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
    let (px, pz) = (x - a - t * dx, z - b - t * dz);
    if px * px + pz * pz >= (w * 0.5 + gap) * (w * 0.5 + gap) {
        return false;
    }
    // The web looks only at roads listed in the 40 m bin of the point.
    let inside = |p: f64, [first, last]: [f64; 2]| {
        let p = (p / 40.).floor();
        first <= p && p <= last
    };
    let [across, along] = bins(road);
    inside(x, across) && inside(z, along)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::road_network::{RoadKind, tests::MAP};
    use crate::scene::underpass::buried;

    /// 40 m 칸으로 먼저 거른 답이 칸의 도로를 모두 살핀 답과 같다. 도로를 고친 뒤에도 옛 표가 남지 않는다.
    #[test]
    fn far_roads_are_passed_over_without_a_change() {
        let slow = |s: &Streets, x: f64, z: f64, gap: f64| {
            let cell = |v: f64| (v / 250.).floor() as i32;
            let mut cells = (cell(x - 110.)..=cell(x + 110.)).flat_map(|i| (cell(z - 110.)..=cell(z + 110.)).map(move |j| (i, j)));
            let bin = |v: f64| (v / 40.).floor();
            let covers = |r: &Road| {
                let (dx, dz) = (r.u - r.x, r.v - r.z);
                let t = js::max(0., js::min(1., ((x - r.x) * dx + (z - r.z) * dz) / (dx * dx + dz * dz)));
                let (px, pz) = (x - r.x - t * dx, z - r.z - t * dz);
                let far = r.width * 0.5 + 5.;
                let inside = |p: f64, a: f64, b: f64| bin(a.min(b) - far) <= bin(p) && bin(p) <= bin(a.max(b) + far);
                !(px * px + pz * pz >= (r.width * 0.5 + gap) * (r.width * 0.5 + gap)) && inside(x, r.x, r.u) && inside(z, r.z, r.v)
            };
            cells.any(|c| s.tiles.contains(&c) && s.roads.corrected(c).any(|id| !buried(&s.roads[id]) && covers(&s.roads[id])))
        };
        // 서울역과 시청 둘레. 한 칸은 비워 둔다.
        let tiles: HashSet<Cell> = (-5..=2).flat_map(|i| (-1..=7).map(move |j| (i, j))).filter(|c| *c != (-1, 2)).collect();
        let open = Streets { roads: RoadNetwork::new(MAP.clone()).finish(), tiles: Arc::new(tiles) };
        let check = |s: &Streets| {
            let mut seen = [0; 2];
            let mut same = |x: f64, z: f64, gap: f64| {
                let on = s.contains(x, z, gap);
                assert_eq!(on, slow(s, x, z, gap), "{x} {z} {gap}");
                seen[usize::from(on)] += 1;
            };
            for x in js::through(-1400., 900., 23.7) {
                for z in js::through(-400., 2100., 23.7) {
                    [-2., 0., 0.9, 6., 40.].into_iter().for_each(|gap| same(x, z, gap));
                }
            }
            // 도로의 가장자리와 40 m 칸의 경계 바로 안팎.
            for r in s.tiles.iter().flat_map(|c| s.roads.corrected(*c)).map(|id| &s.roads[id]).step_by(7) {
                let long = js::hypot(&[r.u - r.x, r.v - r.z]);
                let (dx, dz) = ((r.u - r.x) / long, (r.v - r.z) / long);
                for q in [0., r.width / 2. - 1e-9, r.width / 2. + 1e-9, r.width / 2. + 4.99, r.width / 2. + 5.01] {
                    for (x, z) in [(r.x - dz * q, r.z + dx * q), (r.u + dz * q, r.v - dx * q), (r.x - dx * q, r.z - dz * q)] {
                        [0., 5., 30.].into_iter().for_each(|gap| same(x, z, gap));
                        same((x / 40.).round() * 40., z, 5.);
                        same(x, (z / 40.).round() * 40. - 1e-9, 5.);
                    }
                }
            }
            assert!(seen.iter().all(|n| *n > 1000), "{seen:?}");
        };
        check(&open);
        // 물어본 도로망을 베껴 고친다. 땅속의 길은 세지 않는다.
        let mut roads = (*open.roads).clone();
        let new = |z: f64, kind: RoadKind| Road { x: -390., z, u: -350., v: z, width: 14., kind, ..Road::default() };
        roads.push((-2, 5), new(1300., RoadKind::Mapped));
        assert!(!roads.near((-2, 5)).is_empty());
        roads.push((-2, 5), new(1400., RoadKind::Under { mouths: [[-390., 1400.], [-350., 1400.]] }));
        assert_eq!(roads.near((-2, 5)).len(), roads.corrected((-2, 5)).filter(|id| !buried(&roads[*id])).count());
        let changed = Streets { roads: Arc::new(roads), tiles: open.tiles.clone() };
        assert!(changed.contains(-370., 1300., 0.));
        check(&changed);
    }

    #[test]
    fn asphalt_relief_wraps_and_only_follows_aggregate_and_seals() {
        let mut wear = vec![0; 4 * WEAR_SIZE * WEAR_SIZE];
        let left = 4 * (WEAR_SIZE - 1);
        let below = 4 * WEAR_SIZE;
        wear[left] = 255;
        wear[below] = 255;
        let [x, z] = asphalt_slope(&wear, 0, 0);
        assert!((x + 0.1).abs() < 1e-10 && (z - 0.1).abs() < 1e-10);
        wear[left + 1] = 255;
        wear[below + 2] = 255;
        assert_eq!(asphalt_slope(&wear, 0, 0), [x, z]);
        wear[left + 3] = 255;
        assert_eq!(asphalt_slope(&wear, 0, 0), [0., z]);
        wear[0] = 255;
        assert_eq!(asphalt_slope(&wear, 0, WEAR_SIZE - 1), [0., z]);
    }

    #[test]
    fn asphalt_roughness_keeps_grit_stains_and_paint_out_of_the_seal_response() {
        for seal in [0, 64, 128, 255] {
            let bare = asphalt_roughness(&[0, 0, 0, seal], 0, 0);
            for channel in 0..3 {
                let mut sample = [0, 0, 0, seal];
                sample[channel] = 255;
                assert_eq!(asphalt_roughness(&sample, 0, 0), bare);
            }
        }
        assert_eq!(asphalt_roughness(&[255, 255, 255, 0], 0, 0), 1.);
        assert_eq!(asphalt_roughness(&[0, 0, 0, 255], 0, 0), 0.976);
    }

    fn check_asphalt_roughness(wear: &Texture, roughness: &Texture) {
        use crate::texture::Image;

        let Image::Pixels { data: src, .. } = &wear.image else { panic!() };
        let Image::Pixels { format: Format::Rgba8, width: 256, height: 256, data } = &roughness.image else { panic!() };
        assert_eq!(data.len(), 256 * 256 * 4);
        assert!(!roughness.srgb && roughness.mipmaps);
        assert_eq!((roughness.flip_y, roughness.wrap), (wear.flip_y, wear.wrap));
        let mut sum = 0u32;
        for (i, texel) in data.chunks_exact(4).enumerate() {
            // Each output pixel covers the four source alpha samples at the
            // same world location. Check the rounded mean of their responses.
            let row = 4 * WEAR_SIZE;
            let at = 2 * (i / 256) * row + 8 * (i % 256) + 3;
            let seals = [at, at + 4, at + row, at + row + 4];
            let squared = seals.map(|j| u32::from(src[j]).pow(2)).into_iter().sum::<u32>();
            let expected = 255. - 0.024 * f64::from(squared) / (4. * 255.);
            let g = texel[1];
            assert!((f64::from(g) - expected).abs() <= 0.500001, "{i}: {g} vs {expected}");
            assert_eq!(texel, [255, g, 255, 255]);
            sum += u32::from(g);
        }
        let mean = f64::from(sum) / (256. * 256. * 255.);
        assert!((0.995..1.).contains(&mean), "{mean}");
    }

    #[test]
    fn asphalt_world_maps_share_the_wear_grid_without_leaking_to_other_materials() {
        use crate::texture::Image;

        let kit = Surfaces::open();
        road_materials(&kit);
        let road = kit.material(ASPHALT);
        let paint = kit.material(PAINTED);
        let wear = road.map.as_ref().unwrap();
        assert!(Arc::ptr_eq(wear, paint.map.as_ref().unwrap()));
        let town = Arc::new(Material { name: "Town ground".into(), ..(*road).clone() });
        for other in [paint, town, kit.vertex_material(ASPHALT)] {
            assert!(Arc::ptr_eq(&other, &asphalt_with_world_maps(&kit, other.clone())));
            assert!(other.normal_map.is_none() && other.roughness_map.is_none());
        }
        let detail = asphalt_with_world_maps(&kit, road.clone());
        assert!(road.normal_map.is_none() && road.roughness_map.is_none());
        assert!(Arc::ptr_eq(&road, &kit.material(ASPHALT)));
        assert!(Arc::ptr_eq(wear, detail.map.as_ref().unwrap()));
        assert_eq!(detail.roughness, 0.84);
        assert_eq!(detail.metalness, road.metalness);
        assert_eq!(detail.color, road.color);
        let roughness = detail.roughness_map.as_ref().unwrap();
        check_asphalt_roughness(wear, roughness);
        assert_eq!((detail.normal_scale.x, detail.normal_scale.y), (0.6, 0.6));
        let normal = detail.normal_map.as_ref().unwrap();
        assert_ne!(normal.id, roughness.id);
        assert_eq!(roughness.matrix().elements, normal.matrix().elements);
        for existing in [
            Material { roughness_map: Some(roughness.clone()), ..(*road).clone() },
            Material { normal_map: Some(normal.clone()), ..(*road).clone() },
            Material { bump_map: Some(wear.clone()), ..(*road).clone() },
            Material { map: None, ..(*road).clone() },
        ] {
            let original = Arc::new(existing);
            assert!(Arc::ptr_eq(&original, &asphalt_with_world_maps(&kit, original.clone())));
        }
        assert!(!normal.flip_y && !normal.srgb && normal.mipmaps);
        assert_eq!(normal.wrap, wear.wrap);
        let Image::Pixels { format: Format::Rgba8, width: 256, height: 256, data } = &normal.image else { panic!() };
        assert!(data.chunks_exact(4).any(|p| p[0] < 127 || p[0] > 128));
        assert!(data.chunks_exact(4).all(|p| (115..=140).contains(&p[0]) && (115..=140).contains(&p[1]) && p[2] >= 253 && p[3] == 255));
        assert!(Arc::ptr_eq(&detail, &asphalt_with_world_maps(&kit, detail.clone())));
        kit.edit(ASPHALT, false, |m| m.set_param("roadRain", v2(1., 0.109)));
        let wet = asphalt_with_world_maps(&kit, kit.material(ASPHALT));
        assert_eq!(wet.params, kit.material(ASPHALT).params);
        assert!(Arc::ptr_eq(normal, wet.normal_map.as_ref().unwrap()));
        assert!(Arc::ptr_eq(roughness, wet.roughness_map.as_ref().unwrap()));
        assert_eq!(wet.roughness, detail.roughness);
        let replacement = Arc::new(Material { map: Some(Arc::new(wear.copy())), ..(*road).clone() });
        let updated = asphalt_with_world_maps(&kit, replacement);
        assert!(!Arc::ptr_eq(normal, updated.normal_map.as_ref().unwrap()));
        assert!(!Arc::ptr_eq(roughness, updated.roughness_map.as_ref().unwrap()));
    }

    #[test]
    fn the_light_of_a_street_lamp_lies_on_the_walk() {
        // The top of the walk and of its guide tiles, see `seoul_roads` and `props::placing::surface`.
        let (walk, tiles) = (-0.19_f64 + 0.65_f64 / 2_f64, 0.1695_f64);
        let height = pool_height(false, false);
        assert!(height > walk && height > tiles && height < walk + 0.06_f64, "{height}");
        for (express, web) in [(true, false), (false, true), (true, true)] {
            assert_eq!(pool_height(express, web), 0.079_f64);
        }
    }

    /// Without the switch, or without streets, a lamp keeps the material it had.
    #[test]
    fn a_lamp_goes_back_to_what_it_was() {
        let kit = Surfaces::open();
        for always in [Mat::DIM, Mat::STRIP, Mat::LAMP, Mat::BASE] {
            assert!(lamp_key(true, &kit, always) == always);
        }
        street_materials(&kit);
        for always in [Mat::DIM, Mat::STRIP, Mat::LAMP, Mat::BASE] {
            assert!(lamp_key(false, &kit, always) == always);
            assert!(lamp_key(true, &kit, always) == if WEB_LOOK { always } else { LED });
        }
    }

    /// Nothing on the bridge of Line 3 shines by day.
    #[test]
    fn the_lamps_of_dongho_burn_after_dark() {
        use crate::course::Course;
        use crate::scene::{bridges::spans, seoul_bridges::seoul_bridge};
        use crate::seoul::network::{Database, departure};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K3", 0, 1_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1_f64, &tracks));
        let kit = Surfaces::open();
        street_materials(&kit);
        let draws: Vec<_> = spans(&c).iter().flat_map(|s| seoul_bridge(Batch::new(&c, &kit, ""), s.a, s.b).draws).collect();
        let has = |key: Mat| draws.iter().any(|d| d.material == key);
        assert_eq!([Mat::STRIP, Mat::DIM, Mat::LAMP].map(has), [WEB_LOOK; 3]);
        assert_eq!(has(LED), !WEB_LOOK);
        for (mode, burns) in [(LightMode::Day, false), (LightMode::Dusk, true), (LightMode::Night, true)] {
            street_lighting(&kit, mode, 0_f64);
            assert_eq!(kit.material(LED).color.r > 1., burns);
        }
    }

    #[test]
    fn street_signs_do_not_shine_at_night() {
        let kit = Surfaces::open();
        street_materials(&kit);
        SignSheet::of(&kit);
        let glow = |mode| {
            street_lighting(&kit, mode, 0.);
            kit.material(PANELS).emissive_intensity
        };
        let modes = [LightMode::Day, LightMode::Dusk, LightMode::Night];
        assert_eq!(modes.map(glow), modes.map(|m| sign_glow(m, WEB_LOOK)));
        // By day the sun is added to it, and at night next to nothing.
        let [day, dusk, night] = modes.map(|m| sign_glow(m, false));
        assert!(day <= dusk && dusk <= night && night < 1.5 * day, "{day} {dusk} {night}");
        // The heads of the lamps beside them stay far brighter.
        assert!(kit.material(LED).color.r > 10. * night);
    }

}
