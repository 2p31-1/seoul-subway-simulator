//! 이식한 장면의 모델을 GPU 자료로 바꾼다. 웹 묶음의 레코드와 같은 표에 담기므로 정렬, 제외,
//! 그림자, 셰이더는 두 출처가 똑같이 거친다.
//!
//! 모델 하나의 정점, 인덱스, 인스턴스는 버퍼 세 개에 이어 붙인다. 그리기마다 버퍼를 바꿔 걸지
//! 않고, 모델을 지우면 버퍼도 함께 사라진다.
use super::{
    bias,
    frame::{PANORAMAS, RESERVED},
    gpu::Map,
    material::{Material, kind_name, program_key},
    photos::Photos,
    program, rays,
    scene::{COACH, COMMON, Geometry, Indices, Instances, Placed, Renderer, Stream, Texture, clusters},
    scn::{self, Kind},
    texture::{self, Look},
};
use glam::{DMat4, DVec3};
use seoul_port::{
    geom::{self, Extra, ExtraData, Matrix4, Sphere},
    material::{Change, Mat, Surfaces, mat},
    model::{CoachGeometry, CoachVertex, Instance, LateTextures, Model, ModelId, Range, SceneSink, Shape, Topology},
    scene::open_concrete::skyward,
    stages,
    texture as port,
};
use std::{
    any::Any,
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    sync::{Arc, Weak},
};
use wgpu::{self as g, util::DeviceExt};

/// 이식한 자료의 번호는 여기서 시작한다. 웹 물체의 번호는 이보다 훨씬 작다.
pub const NATIVE: u32 = 1 << 31;

/// 강물 셰이더가 강 반사를 읽는 이름.
const REFLECTED: &str = "reflectedCity";

const _: () = assert!(size_of::<Instance>() == size_of::<Placed>() && size_of::<CoachVertex>() == 40);

/// 인스턴스와 객차 정점의 쓰임. 고쳐 쓰기 전에 앞 장의 것을 옮겨 가고, 광선을 켤 때 되읽는다.
const PLACES: g::BufferUsages = g::BufferUsages::VERTEX.union(g::BufferUsages::COPY_DST).union(g::BufferUsages::COPY_SRC);

/// 셰이더의 `#define`.
type Defines = BTreeMap<String, serde_json::Value>;

struct Node {
    parent: Option<usize>,
    local: DMat4,
    world: DMat4,
    visible: bool,
    /// 위쪽 마디까지 모두 보이는지.
    shown: bool,
    /// 마지막으로 받은 `set_node_shade`.
    shade: u8,
}

struct Part {
    id: u32,
    node: usize,
    visible: bool,
    layers: u32,
    /// 거리에 따라 보이는 그리기와 지금 보이는지.
    range: Option<(Range, bool)>,
    shape: usize,
    material: (Mat, bool),
    depth: Option<(Mat, bool)>,
}

struct Placement {
    nodes: Vec<Node>,
    parts: Vec<Part>,
}

impl Placement {
    /// `from`과 그 아래 마디를 다시 계산하고 바뀐 마디를 표시한다. 부모는 늘 앞에 있다.
    fn refresh(&mut self, from: usize) -> Vec<bool> {
        let mut dirty = vec![false; self.nodes.len()];
        dirty[from] = true;
        for i in from..self.nodes.len() {
            let parent = self.nodes[i].parent;
            if i != from && !parent.is_some_and(|p| dirty[p]) {
                continue;
            }
            dirty[i] = true;
            let (world, shown) = parent.map_or((DMat4::IDENTITY, true), |p| (self.nodes[p].world, self.nodes[p].shown));
            let node = &mut self.nodes[i];
            node.world = if parent.is_some() { world * node.local } else { node.local };
            node.shown = shown && node.visible;
        }
        dirty
    }
}

/// 같은 원본 화소와 저장 방법이면 텍스처 하나를 함께 쓴다.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Source {
    File(String),
    Memory(usize),
}

struct Picture {
    /// 사진을 아직 푸는 중이면 비어 있다.
    texture: Option<g::Texture>,
    look: Look,
    users: usize,
    /// 원본의 주소를 열쇠로 쓰는 동안 그 주소가 다시 쓰이지 않게 붙든다. 화소는 붙들지 않는다.
    pin: Option<Weak<dyn Any + Send + Sync>>,
    /// 올린 뒤 원본이 화소를 놓았다. 다시 올릴 수 없으므로 원본이 사라질 때까지 남긴다.
    only: bool,
}

struct Loaded {
    id: u32,
    users: usize,
    look: Look,
    picture: Option<(Source, [bool; 4])>,
    /// 사진 대신 읽는 렌더 타깃.
    target: Option<String>,
}

struct Surface {
    id: u32,
    users: usize,
    textures: Vec<u64>,
    /// 셰이더 원문이 아직 오지 않았다.
    waiting: bool,
}

struct Solid {
    id: u32,
    users: usize,
    /// 차체의 갈라 모은 색인에서 바깥 면이 시작하는 자리. 바깥 면이 없으면 None.
    outside: Option<u32>,
    _pin: Weak<dyn Any + Send + Sync>,
}

#[derive(Default)]
pub struct Native {
    kit: Option<Arc<Surfaces>>,
    /// 재질 변경을 어디까지 읽었는지.
    seen: u64,
    /// 재질표에서 지운 것을 어디까지 살폈는지.
    swept: u64,
    next: u32,
    models: BTreeMap<u64, Placement>,
    /// 비교할 때 웹 재질의 차례를 물려받은 재질.
    ranks: HashMap<Mat, u64>,
    shapes: HashMap<usize, Solid>,
    materials: Map<(Mat, bool), Surface>,
    textures: Map<u64, Loaded>,
    photos: Option<Photos>,
    /// 강 반사를 읽는 텍스처.
    mirror: Option<Arc<port::Texture>>,
    /// 배경과 환경맵으로 쓰는 사진의 경로와 번호.
    panoramas: Vec<(String, u32)>,
    /// 큐브 대신 평면 텍스처로 둘 하늘.
    folding: BTreeSet<u32>,
    pictures: HashMap<(Source, [bool; 4]), Picture>,
    /// 자리만 잡아 두었다가 뒤늦게 올린 그림의 수. 줄지 않는다.
    landed: u64,
    /// 쓰는 텍스처는 없지만 원본이 남아 있을 수 있는 그림.
    idle: Vec<(Source, [bool; 4])>,
    /// 웹 묶음에서 새 원문이 왔다. 기다리던 재질을 다시 풀어 본다.
    pub arrived: bool,
    /// 올렸지만 아직 압축하지 않은 그림. [`Renderer::pack_next`]가 하나씩 줄인다.
    raw: VecDeque<(Source, [bool; 4])>,
    /// 첫 화면을 기다리는 동안 GPU를 기다리지 않고 압축한 화소의 수.
    packed: u32,
    /// 다른 스레드가 아직 그리고 있는, 이번 프레임의 그림.
    pub late: Option<Arc<dyn LateTextures>>,
    /// 셰이더 이름마다 가져온 원문의 번호와 정의.
    programs: HashMap<(String, String), (u32, Defines)>,
    /// 화질 낮음. [`DETAILED`]의 줄눈 맵을 빼고 전처럼 그린다.
    plain: bool,
    /// 지금 재질의 그림을 읽는 밉의 치우침. 늘리지 않으면 0이다.
    bias: f32,
}

/// 줄눈과 홈을 노멀맵과 거칠기 맵으로도 나타낸 재질.
const DETAILED: [Mat; 8] = [
    mat("paving"),
    mat("paving-worn"),
    mat("paving-soft"),
    mat("paving-matt"),
    mat("wall-square"),
    mat("wall-mosaic"),
    mat("acoustic-slots"),
    mat("acoustic-folds"),
];

/// 재질표의 재질을 화질에 맞춰 읽는다.
fn surface(kit: &Surfaces, key: (Mat, bool), plain: bool) -> Arc<seoul_port::material::Material> {
    let mut source = if key.1 { kit.vertex_material(key.0) } else { kit.material(key.0) };
    if plain && DETAILED.contains(&key.0) {
        let m = Arc::make_mut(&mut source);
        (m.normal_map, m.roughness_map) = (None, None);
    }
    source
}

fn matrix(m: &Matrix4) -> DMat4 {
    DMat4::from_cols_array(&m.elements)
}

fn ball(s: &Sphere) -> [f64; 4] {
    [s.center.x, s.center.y, s.center.z, s.radius]
}

fn floats(e: &Extra) -> Vec<f32> {
    let n = e.normalized;
    match &e.data {
        ExtraData::F32(v) => v.clone(),
        ExtraData::U8(v) => v.iter().map(|v| if n { *v as f32 / 255. } else { *v as f32 }).collect(),
        ExtraData::I16(v) => v.iter().map(|v| if n { (*v as f32 / 32767.).max(-1.) } else { *v as f32 }).collect(),
    }
}

/// 첫 화면을 기다릴 때 GPU를 기다리지 않고 이어서 압축하는 화소의 수.
const PACK_AT_ONCE: u32 = 4 << 20;

/// 공용 버퍼에서 형상 하나가 차지하는 자리.
struct Slice<'a> {
    vertices: (&'a g::Buffer, u32),
    indices: (&'a Indices, u32),
}

impl Renderer {
    /// 장면의 재질표를 잇는다. 이후의 변경은 [`Self::render`]가 프레임마다 읽는다.
    pub fn surfaces(&mut self, kit: Arc<Surfaces>) {
        self.clear_models();
        if let Some(moves) = &mut self.moves {
            moves.forget();
        }
        self.native.kit = Some(kit);
        (self.native.seen, self.native.swept) = (0, 0);
        self.prepare_frames();
    }

    /// 다음 장은 다른 시점에서 본 것이라 앞 장과 잇지 않는다. 가까운 두 시점은 거리만으로 가릴 수 없다.
    pub fn cut(&mut self) {
        if let Some(moves) = &mut self.moves {
            moves.forget();
        }
    }

    /// 웹 묶음의 재질과 바꿔 비교할 때 그 재질이 그려지던 차례를 준다. 깊이가 같은 면에서 드러난다.
    /// 모델을 넣기 전에 부른다.
    #[cfg(feature = "oracle")]
    pub fn rank_as(&mut self, key: Mat, web: u64) {
        self.native.ranks.insert(key, web);
    }

    /// 웹 묶음의 역 반사(`probe`) 패스에서 뺄 모델을 정한다. 웹은 그동안 열차를 숨긴다.
    /// `apply`가 패스를 새로 만들므로 그 뒤에 부른다.
    pub fn hide_from_probes(&mut self, ids: &[ModelId]) {
        for pass in self.passes.iter_mut().filter(|p| p.name == "probe") {
            pass.hidden = ids.iter().map(|id| id.0).collect();
        }
    }

    pub fn clear_models(&mut self) {
        for id in self.native.models.keys().copied().collect::<Vec<_>>() {
            self.remove(ModelId(id));
        }
        for key in self.native.materials.keys().copied().collect::<Vec<_>>() {
            self.drop_surface(key);
        }
    }

    pub(super) fn kit(&self) -> Option<Arc<Surfaces>> {
        self.native.kit.clone()
    }

    /// 파노라마를 부탁한다. 다 풀면 [`Self::receive_photos`]가 올린다.
    pub(super) fn load_panorama(&mut self, id: u32, path: &str) {
        self.native.panoramas.push((path.into(), id));
        self.photos().request(path);
    }

    /// 큐브로 둔 하늘을 평면으로 되돌리려고 다시 푼다. 다 풀면 [`Self::fold`]가 바꾼다.
    pub(super) fn fold_panorama(&mut self, id: u32) {
        if !self.native.folding.insert(id) {
            return;
        }
        let (_, path) = PANORAMAS.into_iter().find(|p| p.0 == id).expect("파노라마");
        self.photos().request(path);
    }

    pub(super) fn photos(&mut self) -> &mut Photos {
        let public = &self.public;
        self.native.photos.get_or_insert_with(|| Photos::new(public.clone()))
    }

    /// 다시 만든 렌더 타깃을 그것을 읽는 텍스처에 잇는다.
    pub(super) fn show_target(&mut self, id: u32, name: &str) {
        let users: Vec<u32> = self.native.textures.values().filter(|t| t.target.as_deref() == Some(name)).map(|t| t.id).collect();
        for user in &users {
            let view = self.target_view(id);
            if let Some(t) = self.textures.get_mut(user) {
                t.view = view;
            }
        }
        self.rebind(&users);
    }

    fn number(&mut self) -> u32 {
        self.native.next += 1;
        NATIVE + RESERVED + self.native.next
    }

    fn buffer(&self, data: &[u8], usage: g::BufferUsages) -> g::Buffer {
        self.gpu.device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("model"),
            contents: if data.is_empty() { &[0; 16] } else { data },
            usage,
        })
    }

    /// 광선을 쓰는 기기에서는 가속 구조도 이 버퍼에서 만든다.
    fn mesh_buffer(&self, data: &[u8], usage: g::BufferUsages) -> g::Buffer {
        let more = if rays::supported(&self.gpu.device) { g::BufferUsages::BLAS_INPUT } else { g::BufferUsages::empty() };
        self.buffer(data, usage | more)
    }

    /// 색인이 작은 형상은 두 바이트로 올린다. Metal은 가장 큰 값(0xFFFF)을 도형을 끊는 표시로 읽는다. 이어 붙인 형상도 색인은 저마다 0부터 센다.
    fn indices(&self, list: &[u32]) -> Indices {
        let short: Option<Vec<u16>> = list.iter().map(|i| u16::try_from(*i).ok().filter(|i| *i < u16::MAX)).collect();
        let (data, format): (&[u8], _) = match &short {
            Some(short) => (bytemuck::cast_slice(short), g::IndexFormat::Uint16),
            None => (bytemuck::cast_slice(list), g::IndexFormat::Uint32),
        };
        Indices { buffer: self.mesh_buffer(data, g::BufferUsages::INDEX), format, first: 0, count: list.len() as u32 }
    }

    fn stream(&self, e: &Extra, instanced: bool) -> (String, Stream) {
        let stream = Stream {
            buffer: self.vertex_buffer(&floats(e)),
            components: e.size as u32,
            instanced,
        };
        (e.name.into(), stream)
    }

    /// 형상 하나를 올린다. `place`가 있으면 모델의 공용 버퍼에 이미 들어 있다.
    fn solid(&self, s: &geom::Geometry, place: Option<Slice>) -> Geometry {
        // 올릴 때만 만드는 정점은 이 함수가 끝나면 사라진다.
        if s.later.is_some() {
            return Geometry { sphere: s.sphere.as_ref().map(ball), ..self.solid(&s.whole(), None) };
        }
        let count = s.indices.len() as u32;
        let (woven, base, index) = match place {
            Some(p) => (p.vertices.0.clone(), p.vertices.1, Indices { first: p.indices.1, count, ..p.indices.0.clone() }),
            None => (
                self.mesh_buffer(bytemuck::cast_slice(&s.vertices), g::BufferUsages::VERTEX),
                0,
                self.indices(&s.indices),
            ),
        };
        let has = [("position", 3, true), ("normal", 3, s.has.normal), ("uv", 2, s.has.uv), ("color", 3, s.has.color)];
        let own = has.into_iter().filter(|h| h.2).map(|h| (h.0.into(), h.1));
        let extra = s.extra.iter().map(|e| (e.name.into(), e.size as u32));
        let morph = (!s.morphs.is_empty()).then(|| {
            let vertices = s.vertices.len() as u32;
            let layers: Vec<Vec<f32>> = s.morphs.iter().map(|m| m.iter().flat_map(|p| [p[0], p[1], p[2], 0.]).collect()).collect();
            self.morph_table(&layers, vertices, 1, s.morphs_relative)
        });
        Geometry {
            woven,
            layout: &COMMON,
            base,
            attributes: own.chain(extra).collect(),
            streams: s.extra.iter().map(|e| self.stream(e, false)).collect(),
            index: (count > 0).then_some(index),
            vertices: s.vertices.len() as u32,
            range: (0, None),
            instances: None,
            sphere: Some(ball(&s.sphere.unwrap_or_else(|| s.bounding_sphere()))),
            morph,
        }
    }

    /// 객차는 양자화한 정점을 그대로 올린다. 안팎을 가른 차례 `split`은 원래 색인의 뒤에 두고 개수에 넣지 않으므로,
    /// 그것을 찾지 않는 그리기와 그림자와 광선은 원래의 차례 그대로다.
    fn coach(&self, s: &CoachGeometry, split: Option<&[u32]>) -> Geometry {
        let index = match split {
            Some(split) => Indices { count: s.indices.len() as u32, ..self.indices(&[&s.indices[..], split].concat()) },
            None => self.indices(&s.indices),
        };
        let names = [("position", 3), ("uv", 2), ("normal", 3), ("color", 3), ("railFinish", 4), ("railSlide", 2)];
        Geometry {
            woven: self.mesh_buffer(bytemuck::cast_slice(&s.vertices), PLACES),
            layout: &COACH,
            base: 0,
            attributes: names.into_iter().map(|(n, c)| (n.into(), c)).collect(),
            streams: HashMap::new(),
            index: Some(index),
            vertices: s.vertices.len() as u32,
            range: (0, None),
            instances: None,
            sphere: Some(ball(&s.sphere)),
            morph: None,
        }
    }

    /// 인스턴스마다 한 줄인 모프 가중치.
    fn weights(data: &[f32], targets: usize, relative: bool) -> Vec<f32> {
        // 첫 칸은 원형의 몫이다(`InstancedMesh.setMorphAt`).
        data.chunks_exact(targets.max(1))
            .flat_map(|w| {
                let sum: f64 = w.iter().map(|v| *v as f64).sum();
                let base = if relative { 1. } else { (1. - sum) as f32 };
                std::iter::once(base).chain(w.iter().copied())
            })
            .collect()
    }

    /// 텍스처를 올리거나 이미 올린 것을 찾는다.
    fn load_native_texture(&mut self, t: &Arc<port::Texture>) -> u32 {
        if let Some(t) = self.native.textures.get_mut(&t.id) {
            t.users += 1;
            return t.id;
        }
        let look = Look::from(&**t);
        let (source, pin): (Option<Source>, Option<Weak<dyn Any + Send + Sync>>) = match &t.image {
            port::Image::File(path) => (Some(Source::File(path.clone())), None),
            port::Image::Canvas(c) => {
                let weak: Weak<dyn Any + Send + Sync> = Arc::downgrade(&(c.clone() as Arc<dyn Any + Send + Sync>));
                (Some(Source::Memory(Arc::as_ptr(c) as *const () as usize)), Some(weak))
            }
            port::Image::Pixels { data, .. } => {
                let weak: Weak<dyn Any + Send + Sync> = Arc::downgrade(&(data.clone() as Arc<dyn Any + Send + Sync>));
                (Some(Source::Memory(Arc::as_ptr(data) as *const () as usize)), Some(weak))
            }
            port::Image::Baked(b) => (Some(Source::Memory(b.data.as_ptr() as usize)), None),
            port::Image::Target(_) => (None, None),
        };
        let key = source.map(|s| (s, look.storage()));
        let view = match (&key, &t.image) {
            (Some(key), image) => {
                if !self.native.pictures.contains_key(key) {
                    let texture = match image {
                        port::Image::File(path) => {
                            self.photos().request(path);
                            None
                        }
                        _ => Some(self.upload_native(key, image, &look)),
                    };
                    let only = matches!(image, port::Image::Canvas(c) if c.pixels().is_none());
                    let made = Picture { texture, look, users: 0, pin, only };
                    self.native.pictures.insert(key.clone(), made);
                }
                let picture = self.native.pictures.get_mut(key).unwrap();
                picture.users += 1;
                picture.texture.as_ref().map(|t| t.create_view(&Default::default()))
            }
            (None, port::Image::Target(name)) => {
                let view = self.target_named(name);
                if view.is_none() {
                    self.fail(format!("렌더 타깃 {name}"));
                }
                view
            }
            _ => None,
        };
        let id = self.number();
        let m = t.matrix().elements;
        let loaded = Texture {
            view: view.unwrap_or_else(|| self.blank_view()),
            sampler: texture::sharper(&self.gpu.device, &look, self.native.bias),
            channel: t.channel as u8,
            matrix: m,
        };
        self.textures.insert(id, loaded);
        let target = match &t.image {
            port::Image::Target(name) => Some(name.to_string()),
            _ => None,
        };
        let record = Loaded { id, users: 1, look, picture: key, target };
        self.native.textures.insert(t.id, record);
        id
    }

    /// 작게 그려 MetalFX로 늘리는 동안 재질의 그림을 그만큼 또렷한 밉에서 읽는다. 배율이 바뀐 장에만 샘플러를
    /// 새로 만들고, 셰이더는 그대로 쓴다.
    pub(super) fn sharpen(&mut self) {
        let grown = self.film.as_ref().filter(|f| f.scaler.is_some() || f.gather.is_some());
        let bias = grown.filter(|_| bias::able()).map_or(0., |f| bias::of(f.size, f.shown));
        if std::mem::replace(&mut self.native.bias, bias) == bias {
            return;
        }
        let mut users = vec![];
        for t in self.native.textures.values().filter(|t| t.look.mip.is_some()) {
            if let Some(shown) = self.textures.get_mut(&t.id) {
                shown.sampler = texture::sharper(&self.gpu.device, &t.look, bias);
                users.push(t.id);
            }
        }
        self.rebind(&users);
    }

    fn upload_native(&mut self, key: &(Source, [bool; 4]), image: &port::Image, look: &Look) -> g::Texture {
        if let port::Image::Baked(b) = image {
            return texture::upload_baked(&self.gpu.device, &self.gpu.queue, b, look.srgb);
        }
        let (wide, drawn);
        let (size, data): (_, &[u8]) = match image {
            port::Image::Canvas(c) => {
                drawn = c.pixels().unwrap_or_else(|| {
                    self.fail("화소를 놓은 캔버스를 다시 올림".into());
                    vec![0; c.width * c.height * 4].into()
                });
                // 비교 도구는 올린 뒤에도 화소를 읽는다.
                if cfg!(not(feature = "oracle")) {
                    c.uploaded();
                }
                ((c.width as u32, c.height as u32, false), &drawn)
            }
            port::Image::Pixels { format, width, height, data } => {
                let (channels, scalar) = match format {
                    port::Format::Rgba8 => (4, "u8"),
                    port::Format::R8 => (1, "u8"),
                    port::Format::Rg8 => (2, "u8"),
                    port::Format::Rgba16Float => (4, "f16"),
                    port::Format::Rgba32Float => (4, "f32"),
                    port::Format::R32Float => (1, "f32"),
                };
                wide = texture::widen(*width, *height, channels, scalar, data);
                ((*width, *height, wide.half), &wide.data)
            }
            port::Image::File(_) | port::Image::Baked(_) | port::Image::Target(_) => unreachable!("화소가 없는 이미지"),
        };
        if matches!(image, port::Image::Canvas(_)) {
            return self.upload_picture(key, size, data, look);
        }
        // 셰이더가 값으로 읽는 표가 섞여 있어 줄이지 않는다.
        texture::upload(&self.gpu.device, &self.gpu.queue, &mut self.mipper, size, data, look)
    }

    /// 아직 풀고 있는 사진과 미리 만들고 있는 셰이더의 수. 장면을 처음 열 때는 0이 될 때까지
    /// 화면을 내지 않는다.
    pub fn loading(&self) -> usize {
        self.native.photos.as_ref().map_or(0, Photos::pending) + self.gpu.warmer.left()
    }

    /// 풀고 있는 사진을 모두 기다린다.
    pub fn settle(&mut self) {
        self.receive_photos(true);
    }

    /// 다 푼 사진을 올리고 그 사진을 쓰는 재질을 다시 묶는다.
    pub(super) fn receive_photos(&mut self, wait: bool) {
        self.sweep_pictures();
        let Some(photos) = &mut self.native.photos else {
            return;
        };
        let mut users = vec![];
        for (path, pixels) in photos.collect(wait) {
            let pixels = match pixels {
                Ok(p) => p,
                Err(e) => {
                    self.wanted.remove(&path);
                    self.fail(format!("텍스처: {e}"));
                    continue;
                }
            };
            for id in self.native.panoramas.iter().filter(|p| p.0 == path).map(|p| p.1).collect::<Vec<_>>() {
                self.set_panorama(id, &pixels);
            }
            self.native.panoramas.retain(|p| p.0 != path);
            if path.ends_with(".hdr") {
                self.keep_panorama(&path, &pixels);
            }
            if let Err(e) = self.photo_arrived(&path, &pixels) {
                self.fail(format!("텍스처: {e}"));
            }
            let waiting: Vec<_> = self.native.pictures.iter().filter(|(key, p)| p.texture.is_none() && key.0 == Source::File(path.clone())).map(|(key, p)| (key.clone(), p.look)).collect();
            for (key, look) in waiting {
                let made = self.upload_picture(&key, (pixels.width, pixels.height, pixels.half), &pixels.data, &look);
                for t in self.native.textures.values().filter(|t| t.picture.as_ref() == Some(&key)) {
                    if let Some(shown) = self.textures.get_mut(&t.id) {
                        shown.view = made.create_view(&Default::default());
                    }
                    users.push(t.id);
                }
                self.native.pictures.get_mut(&key).unwrap().texture = Some(made);
                self.native.landed += 1;
            }
            if let Some((id, _)) = PANORAMAS.into_iter().find(|p| p.1 == path)
                && self.native.folding.remove(&id)
            {
                self.fold(id, pixels);
            }
        }
        if !users.is_empty() {
            self.rebind(&users);
        }
    }

    /// 사진이나 표지를 올린다. 첫 화면을 기다릴 때는 바로 압축하고, 달리는 중에는 [`Self::pack_next`]에 맡긴다.
    fn upload_picture(&mut self, key: &(Source, [bool; 4]), size: (u32, u32, bool), data: &[u8], look: &Look) -> g::Texture {
        let made = texture::upload(&self.gpu.device, &self.gpu.queue, &mut self.mipper, size, data, look);
        // 밉이 없는 것은 자주 고쳐 쓰는 화면이라 그대로 둔다.
        let Some(packer) = self.mipper.packer.as_ref().filter(|p| made.mip_level_count() > 1 && p.fits(&made)) else {
            return made;
        };
        if !self.is_patient() {
            self.native.raw.push_back(key.clone());
            return made;
        }
        self.native.packed += size.0 * size.1;
        let made = packer.pack(&self.gpu.device, &self.gpu.queue, &self.mipper.gate, made);
        if self.native.packed >= PACK_AT_ONCE {
            // 다 줄인 원본과 임시 버퍼를 놓고 간다.
            self.native.packed = 0;
            self.gpu.device.poll(g::PollType::wait_indefinitely()).unwrap();
        }
        made
    }

    /// 올려 둔 그림을 압축한 것으로 바꾼다. 여러 장을 한꺼번에 줄이면 원본과 임시 버퍼가 모두
    /// 함께 살아 있으므로 한 프레임에 하나만 한다. 그동안은 원본이 보인다.
    pub(super) fn pack_next(&mut self) {
        let Some(packer) = &self.mipper.packer else {
            return;
        };
        while let Some(key) = self.native.raw.pop_front() {
            // 그사이 사라졌거나 고쳐 쓰기 시작한 그림은 건너뛴다.
            let Some(made) = self.native.pictures.get_mut(&key).and_then(|p| p.texture.as_mut()).filter(|t| packer.fits(t)) else {
                continue;
            };
            *made = packer.pack(&self.gpu.device, &self.gpu.queue, &self.mipper.gate, made.clone());
            let users: Vec<u32> = self.native.textures.values().filter(|t| t.picture.as_ref() == Some(&key)).map(|t| t.id).collect();
            for id in &users {
                if let Some(shown) = self.textures.get_mut(id) {
                    shown.view = made.create_view(&Default::default());
                }
            }
            self.rebind(&users);
            return;
        }
    }

    /// 벽이나 바닥처럼 되풀이되는 그림인지. 아직 올라오지 않았으면 없다. 반사의 평균색이 묻는다.
    pub(super) fn pattern(&self, id: u32) -> Option<bool> {
        let t = self.native.textures.values().find(|t| t.id == id)?;
        self.native.pictures.get(t.picture.as_ref()?)?.texture.as_ref()?;
        Some(t.look.wrap == [g::AddressMode::Repeat; 2])
    }

    /// 이 수가 그대로면 [`Self::pattern`]의 답도 그대로다.
    pub(super) fn landed(&self) -> u64 {
        self.native.landed
    }

    fn release_texture(&mut self, key: u64) {
        let Some(t) = self.native.textures.get_mut(&key) else {
            return;
        };
        t.users -= 1;
        if t.users > 0 {
            return;
        }
        let t = self.native.textures.remove(&key).unwrap();
        self.textures.remove(&t.id);
        if let Some(key) = t.picture
            && let Some(p) = self.native.pictures.get_mut(&key)
        {
            p.users -= 1;
            if p.users == 0 && p.only {
                self.native.idle.push(key);
            } else if p.users == 0 {
                self.native.pictures.remove(&key);
            }
        }
    }

    /// 원본이 사라진 그림을 지운다.
    fn sweep_pictures(&mut self) {
        let Native { pictures, idle, .. } = &mut self.native;
        idle.retain(|key| {
            let Some(p) = pictures.get(key) else { return false };
            if p.users == 0 && p.pin.as_ref().is_some_and(|w| w.strong_count() > 0) {
                return true;
            }
            if p.users == 0 {
                pictures.remove(key);
            }
            false
        });
    }

    /// 이름으로 셰이더 원문을 찾아 번호를 준다.
    fn native_program(&mut self, key: &str, kind: &str) -> Option<(u32, Defines)> {
        // 종류가 다르면 이름이 같아도 원문이 다르다.
        let known = (kind.to_string(), key.to_string());
        if let Some(p) = self.native.programs.get(&known) {
            return Some(p.clone());
        }
        let (from, mut source) = match program::source(kind, key) {
            Some(p) => p,
            None => {
                // 표에 없으면 함께 온 웹 묶음에서 찾는다.
                let found = self.materials.values().find(|m| m.key == key && m.kind == kind && m.program.is_some_and(|p| p < NATIVE))?;
                let (from, mut source) = self.programs.get(&found.program?)?.clone();
                source.defines = found.defines.clone();
                (from, source)
            }
        };
        let defines = std::mem::take(&mut source.defines);
        let id = self.number();
        self.programs.insert(id, (from, source));
        self.native.programs.insert(known, (id, defines.clone()));
        Some((id, defines))
    }

    /// 재질표에서 재질을 읽어 쓰는 자료로 바꾼다.
    fn load_surface(&mut self, key: (Mat, bool)) -> u32 {
        let kit = self.native.kit.clone().expect("재질표를 먼저 이어야 합니다.");
        let source = surface(&kit, key, self.native.plain);
        // 웹 재질의 번호는 모두 이보다 작다. 순번은 모델을 넣는 순서대로 매겨진다.
        let rank = self.native.ranks.get(&key.0).copied().unwrap_or(NATIVE as u64 + kit.made(key.0, key.1));
        let name = program_key(&source);
        let program = if name.is_empty() { None } else { self.native_program(&name, kind_name(source.lighting)) };
        let waiting = program.is_none() && !name.is_empty();
        if waiting {
            self.fail(format!("이식한 재질 {}의 셰이더 {name}", source.name));
        }
        let (program, defines) = program.map_or((None, BTreeMap::new()), |(id, d)| (Some(id), d));
        let mut textures = vec![];
        let mut made = Material::native(&source, rank, program, defines, |t| {
            textures.push(t.id);
            self.load_native_texture(t)
        });
        // 강물은 렌더러가 그린 반사를 읽는다. 이식한 재질은 그것을 따로 적지 않는다.
        if made.program.and_then(|p| self.programs.get(&p)).is_some_and(|p| p.1.fragment.contains(REFLECTED)) {
            let mirror = self.native.mirror.get_or_insert_with(|| {
                let image = port::Image::Target("mirror");
                Arc::new(port::Texture { flip_y: false, mipmaps: false, min: port::Filter::Linear, ..port::Texture::new(image) })
            });
            let mirror = mirror.clone();
            textures.push(mirror.id);
            made.structure.textures.insert(REFLECTED.into(), self.load_native_texture(&mirror));
        }
        let (id, users, old) = match self.native.materials.remove(&key) {
            Some(s) => (s.id, s.users, s.textures),
            None => (self.number(), 0, vec![]),
        };
        self.set_material(id, made);
        self.native.materials.insert(key, Surface { id, users, textures, waiting });
        // 새것을 올린 뒤에 놓아야 그대로인 텍스처를 다시 올리지 않는다.
        old.into_iter().for_each(|t| self.release_texture(t));
        id
    }

    /// 그리기 하나가 쓸 재질의 번호. 처음 쓰면 올린다.
    fn use_surface(&mut self, key: (Mat, bool)) -> u32 {
        if !self.native.materials.contains_key(&key) {
            self.load_surface(key);
        }
        let s = self.native.materials.get_mut(&key).unwrap();
        s.users += 1;
        s.id
    }

    fn drop_surface(&mut self, key: (Mat, bool)) {
        if let Some(s) = self.native.materials.remove(&key) {
            self.drop_materials(&[s.id]);
            s.textures.into_iter().for_each(|t| self.release_texture(t));
        }
    }

    /// 지금 아무것도 쓰지 않는 재질과 그 텍스처를 놓는다. 다음에 쓰면 다시 올린다. 메모리가 모자랄 때만
    /// 부른다: 역마다 같은 재질을 다시 올리는 일이 더 든다.
    pub fn spare(&mut self) {
        self.starve();
        self.drop_unused(|_| true);
        self.sweep_pictures();
    }

    /// 쓰는 그리기가 없는 재질 가운데 고른 것을 한꺼번에 놓는다.
    fn drop_unused(&mut self, which: impl Fn(Mat) -> bool) {
        let unused = self.native.materials.iter().filter(|(k, s)| s.users == 0 && which(k.0));
        let unused: Vec<_> = unused.map(|(k, _)| *k).collect();
        let gone: Vec<_> = unused.iter().filter_map(|key| self.native.materials.remove(key)).collect();
        self.drop_materials(&gone.iter().map(|s| s.id).collect::<Vec<_>>());
        gone.into_iter().flat_map(|s| s.textures).for_each(|t| self.release_texture(t));
    }

    /// 화질 낮음과 나머지를 오갈 때 줄눈 맵이 있는 재질을 다시 올린다.
    pub(super) fn set_plain(&mut self, plain: bool) {
        if std::mem::replace(&mut self.native.plain, plain) != plain && self.native.kit.is_some() {
            let keys: Vec<_> = self.native.materials.keys().filter(|k| DETAILED.contains(&k.0)).copied().collect();
            for key in keys {
                self.load_surface(key);
            }
        }
    }

    /// 재질표의 변경을 옮긴다. 값만 바뀐 재질은 유니폼만 다시 쓴다.
    pub(super) fn sync_surfaces(&mut self) {
        let Some(kit) = self.native.kit.clone() else {
            return;
        };
        // 지나온 역의 표지는 모델이 먼저 지워지고 재질표에서는 그 뒤에 빠진다.
        let removals = kit.removals();
        if removals != self.native.swept {
            self.native.swept = removals;
            self.drop_unused(|key| !kit.has(key));
        }
        let (changed, seen) = kit.changed(self.native.seen);
        self.native.seen = seen;
        for (mat, change) in changed {
            for key in [(mat, false), (mat, true)] {
                let Some(s) = self.native.materials.get(&key) else {
                    continue;
                };
                let id = s.id;
                if change == Change::Structure || s.waiting {
                    self.load_surface(key);
                    continue;
                }
                let source = surface(&kit, key, self.native.plain);
                let textures = &self.native.textures;
                let values = Material::native(&source, 0, None, BTreeMap::new(), |t| textures[&t.id].id).values;
                self.set_values(id, values);
            }
        }
        if std::mem::take(&mut self.native.arrived) {
            let waiting: Vec<_> = self.native.materials.iter().filter(|(_, s)| s.waiting).map(|(k, _)| *k).collect();
            for key in waiting {
                self.load_surface(key);
            }
        }
    }

    /// 이 패스에서 보이는 이식한 그리기를 넣은 순서대로 붙인다.
    pub(super) fn add_native(&mut self, list: &mut Vec<u32>, hidden: &[u64], layers: u32, eye: DVec3) {
        for (_, m) in self.native.models.iter_mut().filter(|(id, _)| !hidden.contains(id)) {
            for p in &mut m.parts {
                let node = &m.nodes[p.node];
                if !p.visible || !node.shown || p.layers & layers == 0 {
                    continue;
                }
                if let Some((r, shown)) = &mut p.range {
                    // 중심은 마디와 상관없이 월드 좌표다.
                    let centre = DVec3::new(r.center.x, r.center.y, r.center.z);
                    let far = if *shown { r.far } else { r.far * (1. - r.hysteresis) };
                    *shown = (r.near..far).contains(&eye.distance(centre));
                    if !*shown {
                        continue;
                    }
                }
                list.push(p.id);
            }
        }
    }

    fn part(&self, id: ModelId, draw: usize) -> Option<u32> {
        Some(self.native.models.get(&id.0)?.parts.get(draw)?.id)
    }
}

/// 공용 버퍼에 넣을 수 있는 형상. 모프, 따로 둔 속성, 한 점은 정점 번호가 0부터여야 한다.
fn poolable(s: &geom::Geometry) -> bool {
    s.morphs.is_empty() && s.extra.is_empty() && s.vertices.len() > 1
}

impl SceneSink for Renderer {
    fn begin(&mut self, kit: &Arc<Surfaces>) {
        self.surfaces(kit.clone());
    }

    fn insert(&mut self, model: Model) -> ModelId {
        let _span = stages::during(stages::Stage::Upload);
        self.sync_surfaces();
        let address = |s: &Shape| match s {
            Shape::Standard(g) => Arc::as_ptr(g) as usize,
            Shape::Coach(g) => Arc::as_ptr(g) as usize,
        };
        let mut uses: HashMap<usize, usize> = HashMap::new();
        for d in &model.draws {
            *uses.entry(address(&d.shape)).or_default() += 1;
        }
        // 이 모델만 쓰는 형상과 모든 인스턴스를 이어 붙인다.
        let (mut vertices, mut indices, mut instances) = (vec![], vec![], vec![]);
        let mut pooled: HashMap<usize, (u32, u32)> = HashMap::new();
        for d in &model.draws {
            let key = address(&d.shape);
            if let Shape::Standard(s) = &d.shape
                && Arc::strong_count(s) == uses[&key]
                && poolable(s)
                && !pooled.contains_key(&key)
                && !self.native.shapes.contains_key(&key)
            {
                pooled.insert(key, (vertices.len() as u32, indices.len() as u32));
                vertices.extend_from_slice(&s.vertices);
                indices.extend_from_slice(&s.indices);
            }
            instances.extend_from_slice(&d.instances);
        }
        let vertices = self.mesh_buffer(bytemuck::cast_slice(&vertices), g::BufferUsages::VERTEX);
        let indices = self.indices(&indices);
        let shared = self.buffer(bytemuck::cast_slice(&instances), PLACES);

        let nodes = model.nodes.iter().map(|n| Node {
            parent: n.parent,
            local: matrix(&n.local),
            world: DMat4::IDENTITY,
            visible: n.visible,
            shown: true,
            shade: 0,
        });
        let mut placement = Placement { nodes: nodes.collect(), parts: vec![] };
        placement.refresh(0);
        let mut first = 0;
        for d in model.draws {
            let key = address(&d.shape);
            let (geometry, outside) = match self.native.shapes.get_mut(&key) {
                Some(s) => {
                    s.users += 1;
                    (s.id, s.outside)
                }
                None => {
                    let id = self.number();
                    let place = pooled.get(&key).map(|(v, i)| Slice { vertices: (&vertices, *v), indices: (&indices, *i) });
                    let (made, outside, pin): (_, _, Weak<dyn Any + Send + Sync>) = match &d.shape {
                        Shape::Standard(s) => (self.solid(s, place), None, Arc::downgrade(&(s.clone() as Arc<dyn Any + Send + Sync>))),
                        Shape::Coach(s) => {
                            let (indices, first) = s.parted();
                            let outside = (first < indices.len()).then_some(first as u32);
                            let split = outside.filter(|first| *first > 0).map(|_| &indices[..]);
                            (self.coach(s, split), outside, Arc::downgrade(&(s.clone() as Arc<dyn Any + Send + Sync>)))
                        }
                    };
                    if let (Some(t), Shape::Coach(s)) = (&mut self.tracer, &d.shape) {
                        t.board(id, &s.vertices);
                    }
                    self.geometry.insert(id, made);
                    self.native.shapes.insert(key, Solid { id, users: 1, outside, _pin: pin });
                    (id, outside)
                }
            };
            let material = (d.material, d.vertex_colors);
            let surface = self.use_surface(material);
            let depth = d.depth.map(|m| (m, false));
            let shadow = depth.map(|m| self.use_surface(m));
            let id = self.number();
            let count = d.instances.len() as u32;
            // 웹의 모프 물체는 인스턴스마다 다른 자세를 가질 수 있고, 하나뿐이면 유니폼을 쓴다.
            let targets = self.geometry[&geometry].morph.as_ref().map_or(0, |m| m.count as usize);
            let relative = self.geometry[&geometry].morph.as_ref().is_some_and(|m| m.relative);
            if count > 0 {
                let own = targets > 0 || !d.instance_extra.is_empty() || !d.poses.is_empty();
                let (buffer, at) = if own {
                    (self.buffer(bytemuck::cast_slice(&d.instances), PLACES), 0)
                } else {
                    (shared.clone(), first)
                };
                let weights = (targets > 0 && !d.morph_weights.is_empty()).then(|| {
                    let rows = Self::weights(&d.morph_weights, targets, relative);
                    texture::table(&self.gpu.device, &self.gpu.queue, [targets as u32 + 1, count, 1], g::TextureFormat::R32Float, &rows)
                });
                // 정점을 스스로 배치하거나 자세가 있는 것은 광선이 쓰지 않는다.
                if let Some(t) = self.tracer.as_mut().filter(|_| !own && self.materials[&surface].kind != "ShaderMaterial") {
                    t.place(id, bytemuck::cast_slice(&d.instances));
                }
                let record = Instances {
                    data: vec![],
                    buffer,
                    first: at,
                    capacity: count,
                    coloured: true,
                    morph: weights.as_ref().map(|t| t.create_view(&Default::default())),
                    weights,
                    poses: (!d.poses.is_empty()).then(|| {
                        let size = [d.poses.len() as u32 / count, count, 1];
                        let data = bytemuck::cast_slice(&d.poses);
                        let table = texture::table(&self.gpu.device, &self.gpu.queue, size, g::TextureFormat::Rgba32Float, data);
                        let view = table.create_view(&Default::default());
                        (table, view)
                    }),
                    streams: d.instance_extra.iter().map(|e| self.stream(e, true)).collect(),
                    count,
                    sphere: d.sphere.as_ref().map(ball),
                    // 정점을 스스로 배치하는 셰이더는 형상의 구로 자리를 알 수 없다.
                    clusters: if own || self.materials[&surface].kind == "ShaderMaterial" {
                        vec![]
                    } else {
                        clusters(bytemuck::cast_slice(&d.instances), self.geometry[&geometry].sphere)
                    },
                    parts: None,
                };
                self.instances.insert(id, record);
            }
            first += count;
            let range = d.group.and_then(|k| match &d.shape {
                Shape::Standard(s) => s.groups.get(k).map(|g| (g.start as u32, Some(g.count as u32))),
                Shape::Coach(_) => None,
            });
            let record = scn::Draw {
                id,
                object: id,
                kind: match d.topology {
                    Topology::Triangles => Kind::Mesh,
                    Topology::Points => Kind::Points,
                    Topology::Lines => Kind::Segments,
                },
                geometry,
                material: surface,
                instances: (count > 0).then_some(id),
                range,
                world: placement.nodes[d.node].world,
                group: 0.,
                order: d.order,
                cast: d.cast_shadow,
                receive: d.receive_shadow,
                culled: d.culled,
                morph: (count == 0 && targets > 0).then(|| d.morph_weights.iter().map(|v| *v as f64).collect()),
                depth: shadow,
                sheltered: model.sheltered && !skyward(d.material),
                // 비치는 것은 차례가 그림을 바꾸므로 나누지 않는다.
                outside: outside.filter(|_| !self.materials[&surface].transparent),
                shade: 0,
                night: d.night,
            };
            self.draws.insert(id, Arc::new(record));
            placement.parts.push(Part {
                id,
                node: d.node,
                visible: d.visible,
                layers: d.layers,
                // three.js의 LOD는 먼 쪽 단계가 보이는 상태로 시작한다.
                range: d.range.map(|r| (r, false)),
                shape: key,
                material,
                depth,
            });
        }
        let id = self.number() as u64;
        self.native.models.insert(id, placement);
        ModelId(id)
    }

    fn remove(&mut self, id: ModelId) {
        let Some(model) = self.native.models.remove(&id.0) else {
            return;
        };
        let kit = self.native.kit.clone();
        let (mut gone, mut posed, mut morphed) = (vec![], vec![], vec![]);
        for p in &model.parts {
            if let Some(moves) = &mut self.moves {
                moves.drop_draw(p.id);
            }
            if let Some(t) = &mut self.tracer {
                t.forget(p.id);
            }
            self.draws.remove(&p.id);
            if self.instances.remove(&p.id).is_some_and(|i| i.morph.is_some() || i.poses.is_some()) {
                posed.push(p.id);
            }
            gone.push(p.id);
            if let Some(s) = self.native.shapes.get_mut(&p.shape) {
                s.users -= 1;
                if s.users == 0 {
                    if let Some(moves) = &mut self.moves {
                        moves.drop_shape(s.id);
                    }
                    if self.geometry.remove(&s.id).is_some_and(|g| g.morph.is_some()) {
                        morphed.push(s.id);
                    }
                    self.native.shapes.remove(&p.shape);
                }
            }
            for key in std::iter::once(p.material).chain(p.depth) {
                let Some(s) = self.native.materials.get_mut(&key) else {
                    continue;
                };
                s.users -= 1;
                // 강철처럼 늘 쓰는 재질은 다음 칸이 곧 다시 쓰므로 재질표에 있는 한 남긴다.
                if s.users == 0 && kit.as_ref().is_none_or(|k| !k.has(key.0)) {
                    self.drop_surface(key);
                }
            }
        }
        self.forget_draws(&gone);
        self.forget_poses(&posed, &morphed);
        // 구름과 비의 모형은 장면을 비워도 남는다.
        let weather = self.memory.weather.map(|id| id.0);
        if self.native.models.keys().all(|id| Some(*id) == weather)
            && let Some(t) = &mut self.tracer
        {
            t.leave(&self.gpu.device);
        }
    }

    fn set_transform(&mut self, id: ModelId, node: usize, local: &Matrix4) {
        let Some(m) = self.native.models.get_mut(&id.0) else {
            return;
        };
        m.nodes[node].local = matrix(local);
        let dirty = m.refresh(node);
        for p in m.parts.iter().filter(|p| dirty[p.node]) {
            if let Some(d) = self.draws.get_mut(&p.id) {
                if let Some(moves) = &mut self.moves {
                    moves.worlds.entry(p.id).or_insert(d.world);
                }
                Arc::make_mut(d).world = m.nodes[p.node].world;
            }
        }
    }

    fn set_node_visible(&mut self, id: ModelId, node: usize, visible: bool) {
        if let Some(m) = self.native.models.get_mut(&id.0)
            && m.nodes[node].visible != visible
        {
            m.nodes[node].visible = visible;
            m.refresh(node);
        }
    }

    fn set_node_shade(&mut self, id: ModelId, node: usize, share: f64) {
        let shade = (share.clamp(0., 1.) * f64::from(scn::SHADES)).round() as u8;
        let Some(m) = self.native.models.get_mut(&id.0).filter(|m| m.nodes[node].shade != shade) else {
            return;
        };
        m.nodes[node].shade = shade;
        let below = m.refresh(node);
        for p in m.parts.iter().filter(|p| below[p.node]) {
            if let Some(d) = self.draws.get_mut(&p.id).filter(|d| d.outside.is_some()) {
                Arc::make_mut(d).shade = shade;
            }
        }
    }

    fn set_draw_visible(&mut self, id: ModelId, draw: usize, visible: bool) {
        if let Some(m) = self.native.models.get_mut(&id.0) {
            m.parts[draw].visible = visible;
        }
    }

    fn set_draw_shadow(&mut self, id: ModelId, draw: usize, cast: bool, receive: bool) {
        if let Some(d) = self.part(id, draw).and_then(|id| self.draws.get_mut(&id))
            && (d.cast, d.receive) != (cast, receive)
        {
            let d = Arc::make_mut(d);
            (d.cast, d.receive) = (cast, receive);
        }
    }

    fn write_vertices(&mut self, id: ModelId, draw: usize, first: usize, vertices: &[CoachVertex]) {
        let geometry = self.part(id, draw).and_then(|id| self.draws.get(&id)).map(|d| d.geometry);
        let Some((geometry, shape)) = geometry.and_then(|id| Some((id, self.geometry.get(&id)?))) else {
            return;
        };
        if let Some(t) = &mut self.tracer {
            t.stir(geometry);
        }
        let at = (first * size_of::<CoachVertex>()) as u64;
        if let Some(moves) = &mut self.moves {
            moves.bend(&self.gpu.device, &mut self.uploads, geometry, &shape.woven, [at, size_of_val(vertices) as u64]);
        }
        self.uploads.push(&shape.woven, at, bytemuck::cast_slice(vertices));
    }

    fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]) {
        let Some(part) = self.part(id, draw) else {
            return;
        };
        let Some(i) = self.instances.get_mut(&part) else {
            return;
        };
        i.clusters.clear();
        assert!(first + instances.len() <= i.capacity as usize, "인스턴스가 처음 개수를 넘습니다.");
        if let Some(moves) = &mut self.moves {
            moves.keep(&self.gpu.device, &mut self.uploads, part, i);
        }
        if let Some(t) = &mut self.tracer {
            t.move_to(part, first, bytemuck::cast_slice(instances));
        }
        let at = (i.first as usize + first) * size_of::<Instance>();
        self.uploads.push(&i.buffer, at as u64, bytemuck::cast_slice(instances));
        if self.uploads.is_heavy() {
            let part = self.uploads.flush(&self.gpu.device);
            self.gpu.gate.send(&self.gpu.queue, part);
        }
    }

    fn follows(&self) -> bool {
        self.moves.is_some()
    }

    fn name_instances(&mut self, id: ModelId, draw: usize, who: &[u64]) {
        let part = self.part(id, draw);
        if let (Some(part), Some(moves)) = (part, &mut self.moves) {
            moves.name(part, who);
        }
    }

    fn set_instance_count(&mut self, id: ModelId, draw: usize, count: usize) {
        let part = self.part(id, draw).filter(|_| count == 0);
        if let (Some(part), Some(moves)) = (part, &mut self.moves) {
            moves.hide(part);
        }
        if let Some(i) = self.part(id, draw).and_then(|id| self.instances.get_mut(&id)) {
            i.count = (count as u32).min(i.capacity);
        }
    }

    fn write_morph_weights(&mut self, id: ModelId, draw: usize, weights: &[f32]) {
        let Some(id) = self.part(id, draw) else {
            return;
        };
        let Some(d) = self.draws.get_mut(&id) else {
            return;
        };
        if d.instances.is_none() {
            Arc::make_mut(d).morph = Some(weights.iter().map(|v| *v as f64).collect());
            return;
        }
        let Some((targets, relative)) = self.geometry[&d.geometry].morph.as_ref().map(|m| (m.count as usize, m.relative)) else {
            return;
        };
        if let Some(table) = &self.instances[&id].weights {
            let rows = Self::weights(weights, targets, relative);
            self.uploads.push_table(table, bytemuck::cast_slice(&rows));
        }
    }

    fn write_poses(&mut self, id: ModelId, draw: usize, poses: &[[f32; 4]]) {
        let table = self.part(id, draw).and_then(|id| self.instances.get(&id)).and_then(|i| i.poses.as_ref());
        if let Some((table, _)) = table {
            self.uploads.push_table(table, bytemuck::cast_slice(poses));
        }
    }

    fn set_parts(&mut self, id: ModelId, draw: usize, seen: &[seoul_port::model::Part], thrown: &[seoul_port::model::Part]) {
        if let Some(i) = self.part(id, draw).and_then(|id| self.instances.get_mut(&id)) {
            i.parts = Some([seen.to_vec(), thrown.to_vec()]);
        }
    }

    fn write_late(&mut self, late: Arc<dyn LateTextures>) {
        self.native.late = Some(late);
    }

    fn write_texture(&mut self, texture: u64, rect: [u32; 4], pixels: &[u8]) {
        let Some(t) = self.native.textures.get(&texture) else {
            return;
        };
        let Some((key, p)) = t.picture.as_ref().and_then(|key| Some((key, self.native.pictures.get_mut(key)?))) else {
            return;
        };
        let Some(made) = &mut p.texture else {
            return;
        };
        let plain = texture::unpack(&self.gpu.device, &self.gpu.queue, &mut self.mipper, made, &t.look);
        let fresh = plain.is_some();
        if let Some(plain) = plain {
            *made = plain;
        }
        texture::replace(&self.gpu.device, &self.gpu.queue, &mut self.mipper, made, &t.look, rect, pixels);
        self.native.raw.retain(|k| k != key);
        // 고쳐 쓰는 그림은 또 고쳐 쓰므로 푼 채로 둔다.
        if fresh {
            let users: Vec<u32> = self.native.textures.values().filter(|t| t.picture.as_ref() == Some(key)).map(|t| t.id).collect();
            for id in &users {
                if let Some(shown) = self.textures.get_mut(id) {
                    shown.view = made.create_view(&Default::default());
                }
            }
            self.rebind(&users);
        }
    }
}
