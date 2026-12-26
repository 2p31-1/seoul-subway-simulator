//! `src/scene/street-finish.ts`.
use super::bus_shelter::draw_stop;
use super::cheongdam::cheongdam_lighting;
use super::geometry::{random, Batch, OnStreet};
use super::korean_stalls::{COUNTERS, counter_glow};
use super::road_grade::{Cell, Road, RoadNetwork};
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
const POOLS: Mat = mat("Street lighting");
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
                text(name, 128., 49., 48., 165.);
                c.set_stroke_style(css("#f1f0e5"));
                c.set_line_width(2.7);
                c.begin_path();
                c.ellipse(128., 32., 111., 28., 0., 0., PI * 2.);
                c.stroke();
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

/// One repeating data map shared by asphalt, stripes and crossing symbols.
/// R aggregate, G stains, B paint adhesion, A sealed cracks. All layers use
/// map metres so a lane stripe and the road under it agree at every seam.
pub fn road_wear_map() -> Texture {
    const SIZE: usize = 512;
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
        kit.set(
            "Street lighting",
            Material {
                map: Some(Arc::new(map)),
                transparent: true,
                opacity: 0.,
                blending: Blending::Additive,
                depth_write: false,
                ..Material::basic()
            },
        );
        kit.set("Street LEDs", Material { color: color(0xbfc3c0), ..Material::basic() });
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
fn sign_glow(mode: LightMode, web: bool) -> f64 {
    match mode {
        LightMode::Night if web => 0.38,
        LightMode::Dusk if web => 0.26,
        LightMode::Night => 0.12,
        LightMode::Dusk => 0.11,
        LightMode::Day => 0.096,
    }
}
/// `rain` is 1 at the usual strength and 2 at the most.
pub fn street_lighting(kit: &Surfaces, mode: LightMode, rain: f64) {
    let by = |night: f64, dusk: f64, day: f64| match mode {
        LightMode::Night => night,
        LightMode::Dusk => dusk,
        LightMode::Day => day,
    };
    for key in [ASPHALT, PAINTED].into_iter().chain(super::town::SURFACES) {
        if kit.has(key) {
            kit.edit(key, false, |m| m.set_param("roadRain", v2(rain, by(0.109, 0.38, 1.))));
        }
    }
    if kit.has(LED) {
        let k = by(2.91, 1.42, 0.6);
        kit.edit(LED, false, |m| m.color = rgb(k, k, k));
    }
    if kit.has(POOLS) {
        kit.edit(POOLS, false, |m| {
            m.visible = mode != LightMode::Day;
            m.opacity = by(0.106, 0.047, 0.047) * (1. + 0.32 * rain.min(1.));
        });
    }
    if !WEB_LOOK && kit.has(COUNTERS) {
        kit.edit(COUNTERS, false, |m| m.visible = mode != LightMode::Day);
    }
    if kit.has(PANELS) {
        kit.edit(PANELS, false, |m| m.emissive_intensity = sign_glow(mode, WEB_LOOK));
    }
    cheongdam_lighting(kit);
}
/// Headlamp pools share the time-of-day fade and radial falloff of the
/// street luminaires. The material belongs to the route's surface kit.
pub fn road_light_material(kit: &Surfaces) -> Mat {
    street_materials(kit);
    POOLS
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
}
/// Integrated triangular street-light arm and separate pedestrian-side tray.
/// https://news.seoul.go.kr/gov/archives/539324
/// Seoul public design certification 945. Dimensions and siting are estimates.
pub fn street_lamp(b: &Batch, signs: &StreetSigns, site: &LampSite) {
    let &LampSite { at, rot, t, edge, outside, width, yaw, road_name, english, at_crossing, speed, express, overhead } = site;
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
    lamp_pool(b, point(reach, pool_height(express, WEB_LOOK)), rot, 10., 14.);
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
        for i in cell(x - REACH)..=cell(x + REACH) {
            for j in cell(z - REACH)..=cell(z + REACH) {
                if self.tiles.contains(&(i, j)) && self.roads.corrected((i, j)).any(|id| covers(&self.roads[id], x, z, gap)) {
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
    let r = w * 0.5 + 5.;
    let bin = |v: f64| (v / 40.).floor();
    let inside = |p: f64, a: f64, b: f64| bin(a.min(b) - r) <= bin(p) && bin(p) <= bin(a.max(b) + r);
    inside(x, a, c) && inside(z, b, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::road_signs::road_destination;
    use crate::oracle::{check, course, model, Value};
    use crate::scene::road_network::tests::network;
    use crate::scene::street_trees::{street_trees, Verge};

    #[test]
    fn canvases_equal_the_web() {
        let web = seoul_canvas::trace::Web::run("street-finish");
        web.check("streets.0", draw_pavers);
        web.check("streets.1", draw_pool);
        // The web draws at the first place of the sheet.
        for key in ["bus", "limit|60", "limit|100", "street|을지로|Eulji-ro|"] {
            web.check(&format!("{key}.0"), |c, _, _| {
                c.save();
                c.translate(0., 0.);
                draw_label(c, key);
                c.restore();
            });
        }
    }

    struct Ground;
    impl crate::scene::land::Surface for Ground {
        fn ground(&self, x: f64, z: f64) -> f64 {
            14. + (x / 64.).floor() % 7. * 0.83 + (z / 96.).floor() % 5. * 1.17 + 0.001 * (x % 64.)
        }
    }
    impl crate::scene::land::Land for Ground {
        fn water(&self, x: f64, z: f64) -> bool {
            (x / 32.).floor() % 11. == 0. && (z / 32.).floor() % 7. == 0.
        }
        fn on_track(&self, x: f64, _: f64, w: f64, _: f64, _: f64) -> bool {
            ((x + w) / 90.).floor() % 13. == 3.
        }
    }
    fn frame(i: usize) -> (impl Fn(f64, f64, f64) -> Vector3, f64, Quaternion) {
        let n = i as f64;
        let (a, x, z) = (n * 0.71, 500. + n * 83., -300. + n * 61.);
        let (dx, dz, rise) = (js::sin(a), js::cos(a), ((i % 4) as f64 - 1.5) * 0.02);
        let at = move |t: f64, q: f64, y: f64| v3(x + dx * t - dz * q, 21. + rise * t + y, z + dz * t + dx * q);
        (at, js::atan2(dx, dz), *Quaternion::default().set_from_euler(Euler::ordered(0.02 * n, a, 0., Order::YXZ)))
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

    #[test]
    fn same_as_web() {
        let kit = Surfaces::open();
        street_materials(&kit);
        check("scene/street-finish", |case, input| match case {
            "wear" => (&road_wear_map()).into(),
            "materials" => {
                SignSheet::of(&kit);
                let list = || {
                    let one = |key| {
                        let m = kit.material(key);
                        let lit = m.lighting == crate::material::Lighting::Standard;
                        let glow: Value = if lit { m.emissive_intensity.into() } else { Value::Null };
                        Value::List(vec![m.opacity.into(), m.visible.into(), glow, m.color.into()])
                    };
                    Value::List([ASPHALT, PAINTED, SIDEWALK, POOLS, LED, PANELS].map(one).into())
                };
                let mut out = vec![];
                for (mode, weather) in [
                    (LightMode::Day, Weather::Clear),
                    (LightMode::Dusk, Weather::Rain),
                    (LightMode::Night, Weather::Snow),
                    (LightMode::Night, Weather::Rain),
                ] {
                    street_lighting(&kit, mode, f64::from(u8::from(weather == Weather::Rain)));
                    out.push(list());
                }
                Value::List(out)
            }
            "lamps" => {
                // Nothing has lit this one yet.
                let kit = Surfaces::open();
                street_materials(&kit);
                let b = Batch::new(&course(input), &kit, "");
                let mut signs = StreetSigns::new(&kit);
                for i in 0..24 {
                    let width = [7., 10., 14., 23.4][i % 4];
                    let (at, yaw, rot) = frame(i);
                    let (edge, express) = (width / 2., i % 7 == 3);
                    let english = if i % 2 == 1 { format!("Road {}", i % 5) } else { String::new() };
                    street_lamp(
                        &b,
                        &signs,
                        &LampSite {
                            at: &at,
                            rot,
                            t: 9. + i as f64 * 0.3,
                            edge,
                            outside: edge + if express { -0.12 } else { 0.87 },
                            overhead: None,
                            width,
                            yaw,
                            road_name: ["강남대로", "세종대로", "통일로", "", "종로", "테헤란로"][i % 6],
                            english: &english,
                            at_crossing: i % 3 == 0,
                            speed: if i % 5 == 0 { 50. } else { 0. },
                            express,
                        },
                    );
                    signs.surface(&b, if i % 2 == 1 { "bus" } else { "limit|60" }, Matrix4::new().make_rotation_y(i as f64));
                }
                let mut made = b.finish();
                signs.claim([&mut made]);
                model(&made, &kit)
            }
            "streets" => {
                let tiles = (4..=8).flat_map(|i| (-4..=0).map(move |j| (i, j))).filter(|(i, j)| (i + j) % 3 != 0).collect();
                let streets = Streets { roads: network(), tiles: Arc::new(tiles) };
                let r = random(77.);
                let one = || {
                    let (x, z) = (950. + r.next() * 1400., -1050. + r.next() * 1400.);
                    streets.contains(x, z, r.next() * 4.5) as u32 as f64
                };
                Value::F64((0..20000).map(|_| one()).collect())
            }
            "trees" => {
                kit.set("Seoul foliage", Material { vertex_colors: true, ..Material::standard() });
                let b = Batch::new(&course(input), &kit, "");
                let seed = random(5.);
                let floor = |x: f64, _: f64, _: f64, _: f64, _: f64| if (x / 60.).floor() % 9. == 0. { 99. } else { f64::NEG_INFINITY };
                for i in 0..90 {
                    let width = [10., 14., 23.4][i % 3];
                    let (at, yaw, _) = frame(i);
                    let sign = if i % 2 == 1 { 1. } else { -1. };
                    use crate::scene::land::Surface;
                    let near = |t: f64, q: f64, y: f64| {
                        let p = at(t, q, y);
                        v3(p.x, Ground.ground(p.x, p.z) + 0.5 + y, p.z)
                    };
                    street_trees(
                        &b,
                        &Ground,
                        &floor,
                        &Verge {
                            at: &near,
                            edge: sign * width / 2.,
                            sign,
                            side: 2.56,
                            from: 1.3,
                            to: 30. + (i % 5) as f64 * 9.,
                            width,
                            yaw,
                            lamp_at: if i % 3 != 0 { 12. } else { f64::INFINITY },
                            crossing_at: if i % 4 != 0 { f64::INFINITY } else { 25. },
                            blocked: &|d, r| js::abs(d - 18.) < r * (i % 2) as f64,
                            seed: &seed,
                            taken: None,
                        },
                    );
                }
                model(&b.finish(), &kit)
            }
            _ => {
                let one = |d: &Value| road_destination(d[0].text(), d[1].num(), d[2].num(), d[3].num()).into();
                Value::List(input.list().iter().map(one).collect())
            }
        });
    }
}
