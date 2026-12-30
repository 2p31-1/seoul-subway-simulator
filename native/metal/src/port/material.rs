//! Materials as plain descriptions. The renderer turns each into a pipeline
//! and a bind group once, when a model that uses it arrives.
use crate::geom::{Color, Vector2, rgb, v2};
use crate::scene::platform_finish::FINISH_KEYS;
use crate::texture::Texture;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};

/// The key of a material: a hash of its web name, worked out by the
/// compiler for fixed names. `const PANEL: Mat = mat("oksu-web");`
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Mat(pub u64);
/// FNV-1a. Use it at run time only where a sign gets its name.
pub const fn mat(name: &str) -> Mat {
    let bytes = name.as_bytes();
    let mut h = 0xcbf29ce484222325u64;
    let mut i = 0;
    while i < bytes.len() {
        h = (h ^ bytes[i] as u64).wrapping_mul(0x100000001b3);
        i += 1;
    }
    Mat(h)
}
impl std::fmt::Debug for Mat {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Mat({:016x})", self.0)
    }
}
/// The look of the web, which nothing asks for any more. Its branches are to go.
pub const WEB_LOOK: bool = false;
/// The materials of materials.ts. Other modules declare their own the same way.
impl Mat {
    pub const BASE: Self = mat("base");
    pub const RUBBER: Self = mat("rubber");
    pub const PAINT: Self = mat("paint");
    pub const STEEL: Self = mat("steel");
    pub const CHROME: Self = mat("chrome");
    pub const GLASS: Self = mat("glass");
    /// The web has one glass. Its comparison sees the doors under that name.
    pub const SCREEN_GLASS: Self = if WEB_LOOK { mat("glass") } else { mat("screen-glass") };
    /// What somebody on a lit platform sees of the same panes in front of a dark track.
    pub const DARK_GLASS: Self = mat("dark-glass");
    /// The other side of a dark pane, seen from the track.
    pub const TRACK_GLASS: Self = mat("track-glass");
    /// Enamelled lintel over the screen doors, `base` on the web.
    pub const DOOR_HEAD: Self = if WEB_LOOK { mat("base") } else { mat("door-head") };
    pub const LIGHT: Self = mat("light");
    pub const DIM: Self = mat("dim");
    pub const GLOOM: Self = mat("gloom");
    pub const RED: Self = mat("red");
    pub const LAMP: Self = mat("lamp");
    pub const STRIP: Self = mat("strip");
    pub const SHADOW: Self = mat("shadow");
    pub const REFLECTION: Self = mat("reflection");
    pub const BUMPS: Self = mat("bumps");
    pub const RIBS: Self = mat("ribs");
    /// Tactile tiles as pale as on the photographs of Line 9, the airport
    /// railway and the Goldline, where blue is about half of red.
    pub const OCHRE_BUMPS: Self = if WEB_LOOK { mat("bumps") } else { mat("bumps-ochre") };
    pub const OCHRE_RIBS: Self = if WEB_LOOK { mat("ribs") } else { mat("ribs-ochre") };
    /// Ribbed slabs of pale stone in the older halls.
    pub const STONE_RIBS: Self = if WEB_LOOK { mat("ribs") } else { mat("ribs-stone") };
    pub const CEMENT: Self = mat("cement");
    pub const LINER: Self = mat("liner");
    pub const BED: Self = mat("bed");
    pub const STONE: Self = mat("stone");
    pub const GRANITE: Self = mat("granite");
    pub const TILE: Self = mat("tile");
    pub const PORCELAIN: Self = mat("porcelain");
    pub const GRIME: Self = mat("grime");
    pub const SLEEPER: Self = mat("sleeper");
    pub const RAIL_WEB: Self = mat("rail-web");
    pub const COLUMN: Self = mat("column");
    pub const SEOUL_PIER: Self = mat("seoul-pier");
    pub const CAST_PANEL: Self = mat("cast-panel");
    /// 두 선로 사이의 기둥처럼 매끈하게 마감한 콘크리트. `BASE`는 표지와 가구도 쓰므로 때를 넣지 못한다.
    pub const PIER: Self = mat("cast-pier");
    /// 지상 구조물의 칠한 철. `PAINT`는 문과 표지도 쓰므로 녹을 넣지 못한다.
    pub const IRON: Self = mat("ironwork");
}
/// Keys are hashes already.
#[derive(Clone, Copy, Default)]
pub struct KeyHasher(u64);
impl std::hash::Hasher for KeyHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0.rotate_left(5) ^ *b as u64).wrapping_mul(0x517cc1b727220a95);
        }
    }
    /// Cells of the map.
    fn write_i32(&mut self, v: i32) {
        self.write_u64(v as u32 as u64);
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517cc1b727220a95);
    }
}
pub type KeyMap<K, V> = HashMap<K, V, std::hash::BuildHasherDefault<KeyHasher>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lighting {
    Standard,
    Lambert,
    /// Unlit.
    Basic,
    Points,
    Sprite,
    Depth,
    /// The program alone decides (`ShaderMaterial`).
    Custom,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Front,
    Back,
    Double,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blending {
    Off,
    Normal,
    Additive,
    Multiply,
    Custom,
}
/// A shader that replaces or patches the plain one, by the name the web
/// gives as `customProgramCacheKey` or the name of a `ShaderMaterial`. The
/// source is translated from the web when the app is built, so ports only
/// name it and fill in the parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Program(pub &'static str);
/// A uniform of the program.
#[derive(Clone, Debug, PartialEq)]
pub enum Param {
    Number(f64),
    /// Vectors, colours, matrices and arrays.
    Numbers(Vec<f64>),
    Texture(Arc<Texture>),
}
impl From<f64> for Param {
    fn from(v: f64) -> Self {
        Self::Number(v)
    }
}
impl From<Vec<f64>> for Param {
    fn from(v: Vec<f64>) -> Self {
        Self::Numbers(v)
    }
}
impl From<Color> for Param {
    fn from(c: Color) -> Self {
        Self::Numbers(vec![c.r, c.g, c.b])
    }
}
impl From<Vector2> for Param {
    fn from(v: Vector2) -> Self {
        Self::Numbers(vec![v.x, v.y])
    }
}
impl From<&Arc<Texture>> for Param {
    fn from(t: &Arc<Texture>) -> Self {
        Self::Texture(t.clone())
    }
}
pub type Map = Option<Arc<Texture>>;

/// Write one with the differences from the web default:
/// `Material { roughness: 0.64, metalness: 0.08, ..Material::standard() }`.
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub name: String,
    pub lighting: Lighting,
    pub color: Color,
    pub emissive: Color,
    pub emissive_intensity: f64,
    pub roughness: f64,
    pub metalness: f64,
    pub opacity: f64,
    pub transparent: bool,
    pub alpha_test: f64,
    pub side: Side,
    pub shadow_side: Option<Side>,
    /// Draw both sides of a transparent surface at once.
    pub force_single_pass: bool,
    pub blending: Blending,
    /// Source, destination and equation, then those of alpha, as three.js numbers.
    pub blend: Option<[f64; 6]>,
    pub depth_write: bool,
    pub depth_test: bool,
    /// `LessEqualDepth` unless the web sets `EqualDepth`.
    pub depth_equal: bool,
    pub color_write: bool,
    pub vertex_colors: bool,
    pub fog: bool,
    pub tone_mapped: bool,
    pub visible: bool,
    /// Factor and units of `polygonOffset`.
    pub polygon_offset: Option<[f64; 2]>,
    pub normal_scale: Vector2,
    pub bump_scale: f64,
    pub ao_map_intensity: f64,
    pub env_map_intensity: f64,
    /// How clearly the surroundings show in the surface, 0 to 1. See polish.rs.
    pub polish: f64,
    /// Lengths and strength of the faint stains of a wide surface. See stain.rs.
    pub stain: [f64; 3],
    /// Darkness of the trails down a wall and how much smoother they are. See stain.rs.
    pub wear: [f64; 2],
    /// Dirt in the joints of tiles, water marks on a ceiling and rust. See stain.rs.
    pub grime: [f64; 3],
    /// How far an unlit surface goes beyond white on an HDR display, 0 to 1. See glare.rs.
    pub glare: f64,
    /// Whether motion blur leaves the surface sharp, and how much larger it is drawn then. See steady.rs.
    pub steady: f64,
    /// Dust in the air. It moves without a depth or a vector of its own, so temporal upscaling draws it afterwards.
    pub airy: bool,
    pub flat_shading: bool,
    /// Of points.
    pub size: f64,
    pub size_attenuation: bool,
    pub map: Map,
    pub normal_map: Map,
    pub roughness_map: Map,
    pub metalness_map: Map,
    pub emissive_map: Map,
    pub alpha_map: Map,
    pub ao_map: Map,
    pub bump_map: Map,
    pub program: Option<Program>,
    pub params: Vec<(&'static str, Param)>,
    /// Weight of rain and snow on the surface, where weather.ts patches the
    /// shader on top of `program`.
    pub weather: Option<f64>,
}
impl Material {
    fn new(lighting: Lighting) -> Self {
        Self {
            name: String::new(),
            lighting,
            color: Color::default(),
            emissive: rgb(0., 0., 0.),
            emissive_intensity: 1.,
            roughness: 1.,
            metalness: 0.,
            opacity: 1.,
            transparent: lighting == Lighting::Sprite,
            alpha_test: 0.,
            side: Side::Front,
            shadow_side: None,
            force_single_pass: lighting == Lighting::Custom,
            blending: Blending::Normal,
            blend: None,
            depth_write: true,
            depth_test: true,
            depth_equal: false,
            color_write: true,
            vertex_colors: false,
            fog: lighting != Lighting::Custom,
            tone_mapped: true,
            visible: true,
            polygon_offset: None,
            normal_scale: v2(1., 1.),
            bump_scale: 1.,
            ao_map_intensity: 1.,
            env_map_intensity: 1.,
            polish: 0.,
            stain: [0.; 3],
            wear: [0.; 2],
            grime: [0.; 3],
            glare: 0.,
            steady: 0.,
            airy: false,
            flat_shading: false,
            size: 1.,
            size_attenuation: true,
            map: None,
            normal_map: None,
            roughness_map: None,
            metalness_map: None,
            emissive_map: None,
            alpha_map: None,
            ao_map: None,
            bump_map: None,
            program: None,
            params: vec![],
            weather: None,
        }
    }
    /// `new T.MeshStandardMaterial()`
    pub fn standard() -> Self {
        Self::new(Lighting::Standard)
    }
    /// `new T.MeshBasicMaterial()`
    pub fn basic() -> Self {
        Self::new(Lighting::Basic)
    }
    pub fn lambert() -> Self {
        Self::new(Lighting::Lambert)
    }
    pub fn points() -> Self {
        Self::new(Lighting::Points)
    }
    pub fn depth() -> Self {
        Self::new(Lighting::Depth)
    }
    /// `new T.ShaderMaterial()`
    pub fn custom(program: Program) -> Self {
        Self { program: Some(program), ..Self::new(Lighting::Custom) }
    }
    pub fn with_program(mut self, program: Program, params: Vec<(&'static str, Param)>) -> Self {
        self.program = Some(program);
        self.params = params;
        self
    }
    fn maps(&self) -> impl Iterator<Item = &Arc<Texture>> {
        let own = [&self.map, &self.normal_map, &self.roughness_map, &self.metalness_map, &self.emissive_map, &self.alpha_map, &self.ao_map, &self.bump_map];
        let more = self.params.iter().filter_map(|(_, p)| if let Param::Texture(t) = p { Some(t) } else { None });
        own.into_iter().flatten().chain(more)
    }
    /// `material.clone()`, which keeps the maps but not a patched shader.
    pub fn plain_copy(&self) -> Self {
        let mut out = self.clone();
        if self.lighting != Lighting::Custom {
            out.program = None;
            out.params.clear();
            out.weather = None;
        }
        out
    }
    pub fn set_param(&mut self, name: &'static str, value: impl Into<Param>) {
        match self.params.iter_mut().find(|p| p.0 == name) {
            Some(slot) => slot.1 = value.into(),
            None => self.params.push((name, value.into())),
        }
    }
}

/// How much of a material is new to the renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Numbers and colours only: write the uniforms again.
    Values,
    /// Shader, textures or fixed state: make the pipeline and bind group anew.
    Structure,
}
impl Material {
    /// Whether two materials need the same pipeline and bind group.
    pub fn same_structure(&self, other: &Self) -> bool {
        let textures = |m: &Self| {
            let maps = [&m.map, &m.normal_map, &m.roughness_map, &m.metalness_map, &m.emissive_map, &m.alpha_map, &m.ao_map, &m.bump_map];
            let mut list: Vec<Option<u64>> = maps.iter().map(|t| t.as_ref().map(|t| t.id)).collect();
            list.extend(m.params.iter().map(|(_, p)| if let Param::Texture(t) = p { Some(t.id) } else { None }));
            list
        };
        let names = |m: &Self| m.params.iter().map(|p| p.0).collect::<Vec<_>>();
        let state = |m: &Self| {
            (
                (m.lighting, m.program, m.side, m.shadow_side, m.force_single_pass, m.blending, m.transparent, m.alpha_test > 0.),
                (m.depth_write, m.depth_test, m.depth_equal, m.color_write, m.vertex_colors, m.fog, m.tone_mapped, m.flat_shading),
                (m.size_attenuation, m.visible),
            )
        };
        state(self) == state(other)
            && self.blend == other.blend
            && self.polygon_offset == other.polygon_offset
            && self.weather == other.weather
            && names(self) == names(other)
            && textures(self) == textures(other)
    }
}

/// three.js의 재질 이름.
pub fn kind_name(lighting: Lighting) -> &'static str {
    match lighting {
        Lighting::Standard => "MeshStandardMaterial",
        Lighting::Lambert => "MeshLambertMaterial",
        Lighting::Basic => "MeshBasicMaterial",
        Lighting::Points => "PointsMaterial",
        Lighting::Sprite => "SpriteMaterial",
        Lighting::Depth => "MeshDepthMaterial",
        Lighting::Custom => "ShaderMaterial",
    }
}

/// 이식한 재질이 쓰는 셰이더의 이름. 웹 묶음의 `key`와 같다.
pub fn program_key(m: &Material) -> String {
    let name = match m.program {
        Some(p) if m.lighting == Lighting::Custom => format!("shader:{}", p.0),
        Some(p) => p.0.into(),
        None => String::new(),
    };
    // weather.ts가 앞선 이름 뒤에 덧붙인다.
    match m.weather {
        Some(weight) => format!("{name}-weather-{weight}"),
        None => name,
    }
}
#[derive(Default)]
struct Entry {
    material: Option<Arc<Material>>,
    /// The copy for meshes with vertex colours.
    vertex: Option<Arc<Material>>,
    /// Batches that show this sign.
    users: usize,
    /// Of the last change, and of the last that was more than values.
    revision: u64,
    structure: u64,
    /// The place of the material and of its copy in the order of `made`.
    /// 0 until the first draw when `order_by_draws` was called before.
    made: [u64; 2],
}
/// `Surfaces` of materials.ts: the materials of one scene, shared by the
/// threads that build chunks and the renderer.
#[derive(Default)]
pub struct Surfaces {
    items: RwLock<KeyMap<Mat, Entry>>,
    revision: AtomicU64,
    by_draws: AtomicBool,
    /// Batches being filled, and the signs to release once there are none.
    /// A batch that found a sign with `has` can own it later.
    building: AtomicUsize,
    unused: Mutex<Vec<Mat>>,
    /// How often something was removed. The models go first and their signs
    /// then, so the renderer has to look once more.
    removals: AtomicU64,
    /// For `WeakMap<Surfaces, …>`.
    pub memo: crate::memo::Memo,
}
impl Surfaces {
    pub fn has(&self, key: Mat) -> bool {
        self.items.read().unwrap().get(&key).is_some_and(|e| e.material.as_ref().is_some_and(|m| !m.name.is_empty()))
    }
    /// Names of the materials set so far, for the tests.
    pub fn names(&self) -> Vec<String> {
        self.items.read().unwrap().values().filter_map(|e| Some(e.material.as_ref()?.name.to_string())).collect()
    }
    /// `set(key, material)`. Returns the key of the name.
    pub fn set(&self, name: &str, mut material: Material) -> Mat {
        material.side = Side::Double;
        material.force_single_pass = true;
        material.name = name.into();
        if material.polish == 0. {
            material.polish = crate::polish::polish(name);
        }
        material.stain = crate::stain::stain(name);
        material.wear = crate::stain::wear(name);
        material.grime = crate::stain::grime(name);
        material.glare = crate::glare::glare(name);
        if material.steady == 0. {
            material.steady = crate::steady::steady(name);
        }
        let key = mat(name);
        let mut items = self.items.write().unwrap();
        let entry = items.entry(key).or_default();
        // Two names with one hash would mix up materials.
        assert!(entry.material.as_ref().is_none_or(|m| m.name == name || m.name.is_empty()), "{name} clashes with another material");
        entry.material = Some(Arc::new(material));
        entry.revision = self.next();
        entry.structure = entry.revision;
        entry.made[0] = self.place(entry.revision);
        key
    }
    /// A material the web never hands to its table. `set` makes every surface
    /// double-sided; this one stays as written.
    pub fn set_apart(&self, name: &str, material: Material) -> Mat {
        let (side, single) = (material.side, material.force_single_pass);
        let key = self.set(name, material);
        self.edit(key, false, |m| (m.side, m.force_single_pass) = (side, single));
        key
    }
    /// Call it only while holding `items` for writing. Otherwise `changed`
    /// could hand out the number before the entry carries it, and that
    /// change would never be seen.
    fn next(&self) -> u64 {
        self.revision.fetch_add(1, Ordering::Relaxed) + 1
    }
    /// `sign(key, texture, brightness)`; the web default is 0.92.
    pub fn sign(&self, name: &str, texture: &Arc<Texture>, brightness: f64) -> Mat {
        let color = rgb(brightness, brightness, brightness);
        self.set(name, Material { map: Some(texture.clone()), color, steady: crate::steady::sign(name), ..Material::basic() })
    }
    /// Draw the maps of everything in a model that are not drawn yet. The threads that build
    /// models do it, or the renderer would when it first shows them, within a frame.
    pub fn draw_maps(&self, model: &crate::model::Model) {
        let keys: std::collections::HashSet<Mat> = model.draws.iter().flat_map(|d| [Some(d.material), d.depth]).flatten().collect();
        for key in keys {
            for map in self.material(key).maps() {
                if let crate::texture::Image::Canvas(c) = &map.image {
                    c.pixels();
                }
            }
        }
    }
    pub fn material(&self, key: Mat) -> Arc<Material> {
        let find = || self.items.read().unwrap().get(&key).and_then(|e| e.material.clone());
        if let Some(m) = find() {
            return m;
        }
        // Yards and forecourts lay platform stone where no finished station
        // has been built yet.
        if FINISH_KEYS.contains(&key) {
            crate::scene::platform_finish::finish_materials(self);
        }
        find().unwrap_or_else(|| self.stand_in(key))
    }
    /// Plain grey for a key nobody has set. It has no name, so `has` does not
    /// count it and the real one can still take its place. Tests fail here.
    fn stand_in(&self, key: Mat) -> Arc<Material> {
        assert!(cfg!(not(any(test, feature = "oracle"))), "Unknown material {key:?}");
        eprintln!("등록하지 않은 재질 {key:?}을 회색으로 그립니다.");
        let mut items = self.items.write().unwrap();
        let entry = items.entry(key).or_default();
        // Another thread may have set it in the meantime.
        if let Some(m) = &entry.material {
            return m.clone();
        }
        let grey = Arc::new(Material { color: rgb(0.5, 0.5, 0.5), side: Side::Double, force_single_pass: true, ..Material::standard() });
        entry.revision = self.next();
        entry.structure = entry.revision;
        entry.made[0] = self.place(entry.revision);
        entry.material = Some(grey.clone());
        grey
    }
    /// `material(key, true)`. Made from the plain one on first use and not
    /// changed with it afterwards, as in the web.
    pub fn vertex_material(&self, key: Mat) -> Arc<Material> {
        if let Some(m) = self.items.read().unwrap().get(&key).and_then(|e| e.vertex.clone()) {
            return m;
        }
        let plain = self.material(key).plain_copy();
        let mut items = self.items.write().unwrap();
        let entry = items.get_mut(&key).unwrap();
        // Another thread may have made it in the meantime.
        if let Some(m) = &entry.vertex {
            return m.clone();
        }
        entry.revision = self.next();
        entry.structure = entry.revision;
        entry.made[1] = self.place(entry.revision);
        let copy = Arc::new(Material { vertex_colors: true, ..plain });
        entry.vertex = Some(copy.clone());
        copy
    }
    /// Call it before worker threads make materials. From here on the order
    /// of `made` is that of the first draws, not of the threads.
    pub fn order_by_draws(&self, on: bool) {
        self.by_draws.store(on, Ordering::Relaxed);
    }
    fn place(&self, revision: u64) -> u64 {
        if self.by_draws.load(Ordering::Relaxed) { 0 } else { revision }
    }
    /// Grows in the order materials are made, like the ids of three.js that
    /// settle the order of opaque draws: of two faces in one plane the later
    /// one is seen. The renderer asks when it first draws with a material,
    /// in the order models are inserted, which is the same in every run.
    pub fn made(&self, key: Mat, vertex: bool) -> u64 {
        let i = vertex as usize;
        match self.items.read().unwrap().get(&key).map(|e| (e.made[i], if vertex { &e.vertex } else { &e.material }.is_some())) {
            None | Some((0, false)) => return 0,
            Some((0, true)) => {}
            Some((n, _)) => return n,
        }
        let mut items = self.items.write().unwrap();
        let entry = items.get_mut(&key).unwrap();
        if entry.made[i] == 0 {
            entry.made[i] = self.next();
        }
        entry.made[i]
    }
    /// Change a material in place, or its copy with vertex colours.
    pub fn edit(&self, key: Mat, vertex: bool, change: impl FnOnce(&mut Material)) {
        if vertex {
            self.vertex_material(key);
        } else if !self.has(key) {
            self.material(key);
        }
        let mut items = self.items.write().unwrap();
        let entry = items.get_mut(&key).unwrap();
        entry.revision = self.next();
        let slot = if vertex { &mut entry.vertex } else { &mut entry.material }.as_mut().unwrap();
        let old = slot.clone();
        change(Arc::make_mut(slot));
        if !slot.same_structure(&old) {
            entry.structure = entry.revision;
        }
    }
    /// Keys changed after a revision, and the present one. The renderer
    /// asks once a frame.
    pub fn changed(&self, since: u64) -> (Vec<(Mat, Change)>, u64) {
        if self.revision.load(Ordering::Relaxed) == since {
            return (vec![], since);
        }
        let items = self.items.read().unwrap();
        let now = self.revision.load(Ordering::Relaxed);
        let kind = |e: &Entry| if e.structure > since { Change::Structure } else { Change::Values };
        (items.iter().filter(|e| e.1.revision > since).map(|e| (*e.0, kind(e.1))).collect(), now)
    }
    // The same 100 m mark can occur in two different 60 m track batches.
    // Release its map as soon as the final visible owner is gone.
    pub fn own_sign(&self, key: Mat) {
        self.items.write().unwrap().entry(key).or_default().users += 1;
    }
    pub fn drop_sign(&self, key: Mat) {
        let mut items = self.items.write().unwrap();
        if let Some(entry) = items.get_mut(&key) {
            match entry.users {
                0 => {}
                1 if self.building.load(Ordering::SeqCst) == 0 => {
                    items.remove(&key);
                    self.removals.fetch_add(1, Ordering::Release);
                }
                1 => {
                    entry.users = 0;
                    self.unused.lock().unwrap().push(key);
                }
                _ => entry.users -= 1,
            }
        }
    }
    /// Keep signs without an owner until the guard goes.
    pub fn build(self: &Arc<Self>) -> Building {
        self.building.fetch_add(1, Ordering::SeqCst);
        Building(self.clone())
    }
    pub fn remove(&self, keys: &[Mat]) {
        let mut items = self.items.write().unwrap();
        for key in keys {
            items.remove(key);
        }
        self.removals.fetch_add(1, Ordering::Release);
    }
    pub fn removals(&self) -> u64 {
        self.removals.load(Ordering::Acquire)
    }
}
/// Held by a batch while it is filled.
pub struct Building(Arc<Surfaces>);
impl Drop for Building {
    fn drop(&mut self) {
        let kit = &self.0;
        if kit.building.fetch_sub(1, Ordering::SeqCst) != 1 {
            return;
        }
        let mut items = kit.items.write().unwrap();
        // Another batch may have begun. It sees the signs only after this
        // lock, so look at the count once more while holding it.
        if kit.building.load(Ordering::SeqCst) == 0 {
            for key in kit.unused.lock().unwrap().drain(..) {
                if items.get(&key).is_some_and(|e| e.users == 0) {
                    items.remove(&key);
                    kit.removals.fetch_add(1, Ordering::Release);
                }
            }
        }
    }
}

#[test]
fn a_sign_found_by_a_batch_stays() {
    let kit = Arc::new(Surfaces::default());
    let key = kit.set("board", Material::basic());
    kit.own_sign(key);
    let batch = kit.build();
    assert!(kit.has(key));
    kit.drop_sign(key);
    kit.own_sign(key);
    drop(batch);
    assert!(kit.has(key));
    let batch = kit.build();
    kit.drop_sign(key);
    let before = kit.removals();
    drop(batch);
    assert!(!kit.has(key) && kit.removals() > before);
}

#[test]
fn the_renderer_hears_of_each_change_once() {
    let kit = Surfaces::default();
    let key = kit.set("water", Material::standard());
    let (list, seen) = kit.changed(0);
    assert_eq!(list, [(key, Change::Structure)]);
    assert_eq!(kit.changed(seen), (vec![], seen));
    kit.edit(key, false, |m| m.opacity = 0.5);
    let (list, seen) = kit.changed(seen);
    assert_eq!(list, [(key, Change::Values)]);
    kit.edit(key, false, |m| m.transparent = true);
    kit.edit(key, false, |m| m.opacity = 0.4);
    assert_eq!(kit.changed(seen).0, [(key, Change::Structure)]);
}

#[test]
fn later_materials_come_later() {
    let kit = Surfaces::default();
    let (a, b) = (kit.set("a", Material::standard()), kit.set("b", Material::standard()));
    kit.vertex_material(a);
    let first = kit.made(a, true);
    assert!(kit.made(a, false) < kit.made(b, false) && kit.made(b, false) < first);
    kit.edit(a, true, |m| m.weather = Some(0.5));
    kit.vertex_material(a);
    assert_eq!(kit.made(a, true), first);
}
#[test]
fn materials_of_worker_threads_are_ordered_by_their_draws() {
    let kit = Surfaces::default();
    let a = kit.set("a", Material::standard());
    let early = kit.made(a, false);
    kit.order_by_draws(true);
    let b = kit.set("b", Material::standard());
    kit.vertex_material(a);
    kit.vertex_material(b);
    let order = [kit.made(b, true), kit.made(a, true), kit.made(b, false)];
    assert!(early < order[0] && order.is_sorted() && order[0] < order[1] && order[1] < order[2]);
    assert_eq!([kit.made(b, true), kit.made(a, true), kit.made(b, false)], order);
    assert_eq!(kit.made(a, false), early);
}
