//! 장면 패스. 정렬, 제외, 그림자, 유니폼 값을 three.js r187의 `WebGLRenderer`에 맞춘다.
use super::{
    canvas::Canvases,
    environment::{Filtered, Filters},
    film::{Film, HDR},
    glsl::Dimension,
    gpu::{DEPTH, From, Gpu, Input, Object, State, Values, write},
    profile::{Profiler, Stamp},
    program::{LIBRARY, Lights, Params, Source},
    scn::{self, Background, Bundle, Frustum, Light, Pass},
    texture::{self, Mipper},
};
use glam::{DMat3, DMat4, DVec3, DVec4};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
};
use wgpu::{self as g, util::DeviceExt};

/// 모든 지오메트리가 함께 쓰는 정점 배치: 이름, 자리(실수 단위), 성분 수.
///
/// 배치가 지오메트리마다 다르면 같은 셰이더라도 파이프라인을 새로 컴파일해야 한다.
/// 이식한 장면의 `Vertex`(44바이트)와 같다. 알파가 있는 정점색은 따로 둔다.
const WOVEN: [(&str, usize, usize); 4] = [("position", 0, 3), ("normal", 3, 3), ("uv", 6, 2), ("color", 8, 3)];
const WOVEN_STRIDE: usize = 11;

/// 인스턴스 하나: 행렬의 열 넷에서 위 세 행, 그다음 선형 색. 이식한 장면의 `Instance`와 같다.
pub(super) type Placed = [f32; 15];
const PLACED: Placed = [1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0., 1., 1., 1.];

/// 고정 배치에 없는 정점 속성과 인스턴스별 속성.
struct Stream {
    buffer: g::Buffer,
    components: u32,
    instanced: bool,
}

struct MorphTable {
    view: g::TextureView,
    size: [u32; 2],
    count: u32,
    stride: u8,
    relative: bool,
}

struct Geometry {
    /// 정점별 속성을 한 버퍼에 엮는다. 그리기마다 버퍼를 한 번만 건다.
    woven: g::Buffer,
    /// 원래 있던 속성의 이름과 성분 수.
    attributes: HashMap<String, u32>,
    streams: HashMap<String, Stream>,
    index: Option<(g::Buffer, u32)>,
    vertices: u32,
    range: (u32, Option<u32>),
    instances: Option<u32>,
    sphere: Option<[f64; 4]>,
    morph: Option<MorphTable>,
}

struct Instances {
    data: Vec<Placed>,
    buffer: g::Buffer,
    /// 웹 물체에 `instanceColor`가 있는지. 없으면 색을 읽지 않는 셰이더를 쓴다.
    coloured: bool,
    morph: Option<g::TextureView>,
    count: u32,
    sphere: Option<[f64; 4]>,
}

struct Texture {
    view: g::TextureView,
    sampler: g::Sampler,
    channel: u8,
    matrix: [f64; 9],
}

struct Target {
    texture: g::Texture,
    format: g::TextureFormat,
    cube: bool,
    size: [u32; 2],
}

struct Blank {
    flat: g::TextureView,
    array: g::TextureView,
    cube: g::TextureView,
    depth: g::TextureView,
    sampler: g::Sampler,
    compare: g::Sampler,
    vertices: g::Buffer,
    dfg: g::TextureView,
}

/// 그리기 하나에 필요한 모든 자리 번호. 유니폼 버퍼를 채운 뒤 한꺼번에 기록한다.
struct Item {
    pipeline: usize,
    shader: usize,
    offsets: [u32; 3],
    /// 바인드 그룹을 다시 쓰기 위한 열쇠.
    keys: [u64; 3],
    geometry: u32,
    instances: Option<u32>,
    range: (u32, u32),
    copies: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Output {
    color: Option<g::TextureFormat>,
    samples: u32,
}

/// 패스 전체에 같은 값.
struct Context {
    values: Values,
    view: DMat4,
    lights: Lights,
    fog: bool,
    environment: Option<u32>,
    reach: Option<(u32, u32)>,
    output: Output,
    blocks: HashMap<usize, u32>,
}

#[derive(Default)]
struct Arena {
    data: Vec<u8>,
}

impl Arena {
    const LIMIT: u64 = 32 << 20;
    fn push(&mut self, block: &[u8]) -> u32 {
        let at = self.data.len();
        self.data.extend_from_slice(block);
        self.data.resize(self.data.len().next_multiple_of(256), 0);
        at as u32
    }
}

/// 그리기마다 바뀌지 않는 준비 결과.
#[derive(Clone)]
struct Prepared {
    shader: usize,
    pipeline: usize,
}

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
struct Slot {
    draw: u32,
    material: u32,
    /// 조명 개수, 안개, 환경맵, 출력 형식을 묶은 번호.
    class: u32,
    /// 재질의 면을 바꿔 그릴 때 쓴다.
    side: u8,
    mirrored: bool,
}

pub struct Stats {
    pub draws: usize,
    pub triangles: u64,
    pub skipped: BTreeMap<String, usize>,
}

pub struct Renderer {
    pub gpu: Gpu,
    public: PathBuf,
    mipper: Mipper,
    filters: Filters,
    geometry: HashMap<u32, Geometry>,
    instances: HashMap<u32, Instances>,
    images: HashMap<u32, scn::Image>,
    pixels: HashMap<u32, texture::Pixels>,
    /// 화소 없이 명령만 온 캔버스가 있다.
    replays: bool,
    samplers: HashMap<u32, scn::Texture>,
    textures: HashMap<u32, Texture>,
    targets: HashMap<u32, Target>,
    probes: HashMap<u32, scn::Probe>,
    environments: HashMap<u32, Filtered>,
    skies: HashMap<u32, g::TextureView>,
    programs: HashMap<u32, (u64, Source)>,
    materials: HashMap<u32, scn::Material>,
    uniforms: HashMap<u32, Values>,
    /// 프로그램의 자리에 맞춰 쓴 재질 값.
    blocks: HashMap<(usize, u32), Vec<u8>>,
    draws: HashMap<u32, Arc<scn::Draw>>,
    passes: Vec<Pass>,
    /// 지금 패스 목록을 이미 그렸다. 렌더 타깃은 새 묶음이 올 때까지 다시 그리지 않는다.
    drawn: bool,
    lists: HashMap<(String, u32, Option<[u32; 4]>), Vec<u32>>,
    frame: scn::Frame,
    prepared: HashMap<Slot, Option<Prepared>>,
    classes: Vec<(Output, Lights, bool, Option<(u32, u32)>)>,
    binds: HashMap<(usize, u8, u64), g::BindGroup>,
    uniform: g::Buffer,
    shadows: HashMap<u32, (g::Texture, g::TextureView)>,
    blank: Blank,
    film: Option<Film>,
    samples: u32,
    drawing: [u32; 2],
    failures: BTreeMap<String, usize>,
    removed: scn::Removed,
    canvases: Canvases,
    blit: Option<(g::TextureFormat, g::RenderPipeline)>,
}

fn flatten(v: &Value, out: &mut Vec<f64>) {
    match v {
        Value::Number(n) => out.push(n.as_f64().unwrap_or(0.)),
        Value::Bool(b) => out.push(*b as u8 as f64),
        Value::Array(a) => a.iter().for_each(|v| flatten(v, out)),
        _ => {}
    }
}

fn texture_id(v: &Value) -> Option<u32> {
    v.get("texture")?.as_u64().map(|v| v as u32)
}

/// three.js `Vector3.transformDirection`.
fn direction(view: &DMat4, v: DVec3) -> Vec<f64> {
    view.transform_vector3(v).normalize_or_zero().to_array().to_vec()
}

/// `Matrix4.makeRotationFromEuler`(XYZ)의 전치.
fn rotation(e: [f64; 3]) -> Vec<f64> {
    let m = DMat3::from_rotation_x(e[0]) * DMat3::from_rotation_y(e[1]) * DMat3::from_rotation_z(e[2]);
    m.transpose().to_cols_array().to_vec()
}

struct ShadowView {
    view: DMat4,
    projection: DMat4,
}

fn shadow_view(light: &Light, shadow: &scn::Shadow) -> ShadowView {
    let c = &shadow.camera;
    let projection = if light.kind == "spot" {
        let far = if light.distance > 0. { light.distance } else { c.far };
        let aspect = shadow.size[0] as f64 / shadow.size[1] as f64;
        DMat4::perspective_rh_gl(2. * light.angle, aspect, c.near, far)
    } else {
        DMat4::orthographic_rh_gl(
            c.left.unwrap_or(-5.),
            c.right.unwrap_or(5.),
            c.bottom.unwrap_or(-5.),
            c.top.unwrap_or(5.),
            c.near,
            c.far,
        )
    };
    ShadowView {
        view: DMat4::look_at_rh(light.position, light.target, DVec3::Y),
        projection,
    }
}

/// 그림자를 던지는 조명이 앞에 온다. 같은 종류 안의 순서는 유지한다.
fn ordered(lights: &[Light]) -> Vec<&Light> {
    let mut list: Vec<_> = lights.iter().collect();
    list.sort_by_key(|l| l.shadow.is_none());
    list
}

fn light_values(lights: &[Light], view: &DMat4) -> (Values, Lights) {
    let mut out = Values::new();
    let mut n = Lights::default();
    let mut matrices = [vec![], vec![]];
    for l in ordered(lights) {
        let colour = (l.color * l.intensity).to_array().to_vec();
        let mut set = |group: &str, i: u8, field: &str, v: Vec<f64>| {
            out.insert(format!("{group}[{i}].{field}"), v);
        };
        let at = view.transform_point3(l.position).to_array().to_vec();
        let aim = direction(view, l.position - l.target);
        match l.kind.as_str() {
            "hemisphere" => {
                let i = n.hemisphere;
                set("hemisphereLights", i, "direction", direction(view, l.position));
                set("hemisphereLights", i, "skyColor", colour);
                set("hemisphereLights", i, "groundColor", (l.ground * l.intensity).to_array().to_vec());
                n.hemisphere += 1;
            }
            "directional" => {
                set("directionalLights", n.directional, "direction", aim);
                set("directionalLights", n.directional, "color", colour);
                n.directional += 1;
            }
            "spot" => {
                let i = n.spot;
                set("spotLights", i, "position", at);
                set("spotLights", i, "direction", aim);
                set("spotLights", i, "color", colour);
                set("spotLights", i, "distance", vec![l.distance]);
                set("spotLights", i, "decay", vec![l.decay]);
                set("spotLights", i, "coneCos", vec![l.angle.cos()]);
                set("spotLights", i, "penumbraCos", vec![(l.angle * (1. - l.penumbra)).cos()]);
                n.spot += 1;
            }
            "point" => {
                let i = n.point;
                set("pointLights", i, "position", at);
                set("pointLights", i, "color", colour);
                set("pointLights", i, "distance", vec![l.distance]);
                set("pointLights", i, "decay", vec![l.decay]);
                n.point += 1;
            }
            _ => {}
        }
        if let Some(s) = &l.shadow {
            let spot = l.kind == "spot";
            let (group, i) = if spot {
                n.spot_shadows += 1;
                ("spotLightShadows", n.spot_shadows - 1)
            } else {
                n.directional_shadows += 1;
                ("directionalLightShadows", n.directional_shadows - 1)
            };
            set(group, i, "shadowIntensity", vec![1.]);
            set(group, i, "shadowBias", vec![s.bias]);
            set(group, i, "shadowNormalBias", vec![s.normal_bias]);
            set(group, i, "shadowRadius", vec![s.radius]);
            set(group, i, "shadowMapSize", s.size.map(f64::from).to_vec());
            let v = shadow_view(l, s);
            let half = DMat4::from_translation(DVec3::splat(0.5)) * DMat4::from_scale(DVec3::splat(0.5));
            matrices[spot as usize].extend((half * v.projection * v.view).to_cols_array());
        }
    }
    let [directional, spot] = matrices;
    out.insert("directionalShadowMatrix".into(), directional);
    out.insert("spotLightMatrix".into(), spot);
    (out, n)
}

fn blend(m: &scn::Material) -> Option<g::BlendState> {
    use g::{BlendComponent as C, BlendFactor as F, BlendOperation::Add};
    if m.blending == "normal" && !m.transparent {
        return None;
    }
    let part = |src_factor, dst_factor| C {
        src_factor,
        dst_factor,
        operation: Add,
    };
    Some(match m.blending.as_str() {
        "none" => return None,
        "additive" => g::BlendState {
            color: part(F::SrcAlpha, F::One),
            alpha: part(F::One, F::One),
        },
        "subtractive" => g::BlendState {
            color: part(F::Zero, F::OneMinusSrc),
            alpha: part(F::Zero, F::One),
        },
        "multiply" => g::BlendState {
            color: part(F::Dst, F::OneMinusSrcAlpha),
            alpha: part(F::Zero, F::One),
        },
        _ => g::BlendState {
            color: part(F::SrcAlpha, F::OneMinusSrcAlpha),
            alpha: part(F::One, F::OneMinusSrcAlpha),
        },
    })
}

fn compare(name: Option<&str>) -> g::CompareFunction {
    use g::CompareFunction::*;
    match name {
        Some("never") => Never,
        Some("always") => Always,
        Some("less") => Less,
        Some("equal") => Equal,
        Some("greater-equal") => GreaterEqual,
        Some("greater") => Greater,
        Some("not-equal") => NotEqual,
        _ => LessEqual,
    }
}

fn hash(text: &[&str]) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

impl Renderer {
    /// 필요한 기능을 갖춘 기기를 새로 연다.
    pub fn headless(public: PathBuf) -> Result<Self, String> {
        let mut desc = g::InstanceDescriptor::new_without_display_handle();
        desc.backends = g::Backends::METAL;
        let instance = g::Instance::new(desc);
        let adapter = pollster::block_on(instance.request_adapter(&g::RequestAdapterOptions {
            power_preference: g::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .map_err(|e| format!("Metal GPU: {e}"))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&Self::device(&adapter)))
            .map_err(|e| format!("Metal device: {e}"))?;
        Ok(Self::new(device, queue, public))
    }

    /// 깊이와 모프 표를 걸러 읽고, 재질 맵과 속성이 많은 프로그램을 담는 한도.
    pub fn device(adapter: &g::Adapter) -> g::DeviceDescriptor<'static> {
        g::DeviceDescriptor {
            label: Some("web scene"),
            required_features: adapter.features() & (g::Features::FLOAT32_FILTERABLE | g::Features::SHADER_BARYCENTRICS | g::Features::TIMESTAMP_QUERY),
            required_limits: adapter.limits(),
            ..Default::default()
        }
    }

    pub fn new(device: g::Device, queue: g::Queue, public: PathBuf) -> Self {
        let separate = device.features().contains(g::Features::SHADER_BARYCENTRICS);
        super::glsl::SEPARATE.store(separate, std::sync::atomic::Ordering::Relaxed);
        let solid = |layers: u32, dimension| {
            device
                .create_texture_with_data(
                    &queue,
                    &g::TextureDescriptor {
                        label: Some("blank"),
                        size: g::Extent3d {
                            width: 1,
                            height: 1,
                            depth_or_array_layers: layers,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: g::TextureDimension::D2,
                        format: g::TextureFormat::Rgba8Unorm,
                        usage: g::TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                    },
                    Default::default(),
                    &[0, 0, 0, 255].repeat(layers as usize),
                )
                .create_view(&g::TextureViewDescriptor {
                    dimension: Some(dimension),
                    ..Default::default()
                })
        };
        let lut = &LIBRARY.dfg;
        let dfg: Vec<u8> = lut.data.iter().flat_map(|v| texture::to_half(*v).to_le_bytes()).collect();
        let dfg = device
            .create_texture_with_data(
                &queue,
                &g::TextureDescriptor {
                    label: Some("DFG"),
                    size: g::Extent3d {
                        width: lut.size,
                        height: lut.size,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: g::TextureDimension::D2,
                    format: g::TextureFormat::Rg16Float,
                    usage: g::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                Default::default(),
                &dfg,
            )
            .create_view(&Default::default());
        let linear = g::SamplerDescriptor {
            mag_filter: g::FilterMode::Linear,
            min_filter: g::FilterMode::Linear,
            ..Default::default()
        };
        let blank = Blank {
            flat: solid(1, g::TextureViewDimension::D2),
            array: solid(1, g::TextureViewDimension::D2Array),
            cube: solid(6, g::TextureViewDimension::Cube),
            depth: device
                .create_texture(&g::TextureDescriptor {
                    label: Some("blank depth"),
                    size: Default::default(),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: g::TextureDimension::D2,
                    format: DEPTH,
                    usage: g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                })
                .create_view(&Default::default()),
            sampler: device.create_sampler(&linear),
            compare: device.create_sampler(&g::SamplerDescriptor {
                compare: Some(g::CompareFunction::LessEqual),
                ..linear
            }),
            // WebGL에서 꺼진 속성은 (0, 0, 0, 1)로 읽힌다.
            vertices: device.create_buffer_init(&g::util::BufferInitDescriptor {
                label: Some("blank attribute"),
                contents: bytemuck::cast_slice(&[0f32, 0., 0., 1.]),
                usage: g::BufferUsages::VERTEX,
            }),
            dfg,
        };
        let uniform = device.create_buffer(&g::BufferDescriptor {
            label: Some("web uniforms"),
            size: Arena::LIMIT,
            usage: g::BufferUsages::UNIFORM | g::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            mipper: Mipper::new(&device),
            filters: Filters::new(&device),
            gpu: Gpu::new(device, queue),
            public,
            geometry: HashMap::new(),
            instances: HashMap::new(),
            images: HashMap::new(),
            pixels: HashMap::new(),
            replays: false,
            samplers: HashMap::new(),
            textures: HashMap::new(),
            targets: HashMap::new(),
            probes: HashMap::new(),
            environments: HashMap::new(),
            skies: HashMap::new(),
            programs: HashMap::new(),
            materials: HashMap::new(),
            uniforms: HashMap::new(),
            blocks: HashMap::new(),
            draws: HashMap::new(),
            passes: vec![],
            drawn: false,
            lists: HashMap::new(),
            frame: Default::default(),
            prepared: HashMap::new(),
            classes: vec![],
            binds: HashMap::new(),
            uniform,
            shadows: HashMap::new(),
            blank,
            film: None,
            samples: 4,
            drawing: [0; 2],
            failures: BTreeMap::new(),
            removed: Default::default(),
            canvases: Canvases::default(),
            blit: None,
        }
    }

    fn vertex_buffer(&self, data: &[f32]) -> g::Buffer {
        self.gpu.device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("web vertices"),
            contents: if data.is_empty() {
                &[0; 16]
            } else {
                bytemuck::cast_slice(data)
            },
            usage: g::BufferUsages::VERTEX,
        })
    }

    fn load_geometry(&self, record: &scn::Geometry, blob: &[u8]) -> Result<Geometry, String> {
        let mut streams = HashMap::new();
        let count = record.attributes.get("position").map_or(0, |a| a.count);
        let mut woven = vec![0f32; count * WOVEN_STRIDE];
        for (name, a) in &record.attributes {
            let data = a.floats(blob)?;
            let fixed = WOVEN.iter().find(|w| w.0 == name && a.size <= w.2 && a.instanced.is_none());
            if let Some((_, at, size)) = fixed {
                let n = *size.min(&a.size);
                for (vertex, value) in woven.chunks_exact_mut(WOVEN_STRIDE).zip(data.chunks_exact(a.size)) {
                    vertex[*at..at + n].copy_from_slice(&value[..n]);
                }
                continue;
            }
            let stream = Stream {
                buffer: self.vertex_buffer(&data),
                components: a.size as u32,
                instanced: a.instanced.is_some(),
            };
            streams.insert(name.clone(), stream);
        }
        let index = record
            .index
            .as_ref()
            .map(|a| {
                let data = a.integers(blob)?;
                let buffer = self.gpu.device.create_buffer_init(&g::util::BufferInitDescriptor {
                    label: Some("web index"),
                    contents: bytemuck::cast_slice(&data),
                    usage: g::BufferUsages::INDEX,
                });
                Ok::<_, String>((buffer, data.len() as u32))
            })
            .transpose()?;
        let morph = record
            .morph
            .as_ref()
            .map(|m| self.load_morph(m, blob))
            .transpose()?
            .flatten();
        Ok(Geometry {
            woven: self.vertex_buffer(&woven),
            attributes: record.attributes.iter().map(|(n, a)| (n.clone(), a.size as u32)).collect(),
            streams,
            index,
            vertices: record.attributes.get("position").map_or(0, |a| a.count as u32),
            range: record.range,
            instances: record.instance_count,
            sphere: record.sphere,
            morph,
        })
    }

    /// `WebGLMorphtargets`와 같은 배치의 텍스처 배열.
    fn load_morph(&self, m: &scn::Morph, blob: &[u8]) -> Result<Option<MorphTable>, String> {
        let Some(first) = m.attributes.values().next() else {
            return Ok(None);
        };
        let targets = first.len() as u32;
        let vertices = first.first().map_or(0, |a| a.count as u32);
        if targets == 0 || vertices == 0 {
            return Ok(None);
        }
        let stride = if m.attributes.contains_key("color") {
            3
        } else if m.attributes.contains_key("normal") {
            2
        } else {
            1
        };
        let most = self.gpu.device.limits().max_texture_dimension_2d;
        let texels = vertices * stride;
        let size = [texels.min(most), texels.div_ceil(most)];
        let layer = (size[0] * size[1] * 4) as usize;
        let mut data = vec![0f32; layer * targets as usize];
        for (k, name) in ["position", "normal", "color"].iter().enumerate() {
            for (t, a) in m.attributes.get(*name).into_iter().flatten().enumerate() {
                for (v, p) in a.floats(blob)?.chunks_exact(a.size).enumerate() {
                    let at = t * layer + (v * stride as usize + k) * 4;
                    for (c, value) in p.iter().take(4).enumerate() {
                        data[at + c] = *value;
                    }
                    if k == 2 && a.size < 4 {
                        data[at + 3] = 1.;
                    }
                }
            }
        }
        let table = texture::table(
            &self.gpu.device,
            &self.gpu.queue,
            [size[0], size[1], targets],
            g::TextureFormat::Rgba32Float,
            &data,
        );
        Ok(Some(MorphTable {
            view: table.create_view(&g::TextureViewDescriptor {
                dimension: Some(g::TextureViewDimension::D2Array),
                ..Default::default()
            }),
            size,
            count: targets,
            stride: stride as u8,
            relative: m.relative,
        }))
    }

    fn load_instances(&mut self, record: &scn::Instances, blob: &[u8]) -> Result<(), String> {
        let (matrix, colour) = (
            record.matrix.floats(blob)?,
            record.color.as_ref().map(|a| a.floats(blob)).transpose()?,
        );
        let morph = record
            .morph
            .as_ref()
            .map(|m| {
                let data = m.weights.floats(blob)?;
                let rows = data.len() as u32 / m.size.max(1);
                let table = texture::table(
                    &self.gpu.device,
                    &self.gpu.queue,
                    [m.size, rows, 1],
                    g::TextureFormat::R32Float,
                    &data,
                );
                Ok::<_, String>(table.create_view(&Default::default()))
            })
            .transpose()?;
        // 인스턴스 번호와 성분 번호로 흩어진 값을 채운다. 구간이 없으면 처음부터 전부다.
        let fill = |out: &mut [Placed], data: &[f32], size: usize, ranges: &Option<Vec<[usize; 2]>>| {
            let whole = [[0, data.len()]];
            let (mut at, mut low, mut high) = (0, out.len(), 0);
            for [start, count] in ranges.as_deref().unwrap_or(&whole) {
                for k in *start..start + count {
                    let (i, c) = (k / size, k % size);
                    let (v, slot) = (data.get(at), out.get_mut(i));
                    let (Some(v), Some(slot)) = (v, slot) else {
                        return Err("인스턴스 구간".to_string());
                    };
                    at += 1;
                    match (size, c % 4) {
                        (16, 3) => continue,
                        (16, _) => slot[c / 4 * 3 + c % 4] = *v,
                        _ => slot[12 + c] = *v,
                    }
                    (low, high) = (low.min(i), high.max(i + 1));
                }
            }
            Ok((low, high))
        };
        let capacity = (record.capacity as usize).max(record.matrix.count).max(1);
        if let (Some(ranges), Some(old)) = (&record.ranges, self.instances.get_mut(&record.id))
            && old.data.len() >= capacity
        {
            let (mut low, mut high) = fill(&mut old.data, &matrix, 16, &ranges.matrix)?;
            if let Some(data) = &colour {
                let more = fill(&mut old.data, data, 3, &ranges.color)?;
                (low, high) = (low.min(more.0), high.max(more.1));
            }
            if low < high {
                let part = bytemuck::cast_slice(&old.data[low..high]);
                self.gpu.queue.write_buffer(&old.buffer, low as u64 * size_of::<Placed>() as u64, part);
            }
            // 모프 가중치는 구간 없이 늘 전체가 온다. 걷는 승객의 자세가 여기에 담긴다.
            if morph.is_some() {
                old.morph = morph;
                self.binds.retain(|k, _| k.1 != 2);
            }
            old.count = record.count;
            old.sphere = record.sphere;
            return Ok(());
        }
        let mut data = vec![PLACED; capacity];
        fill(&mut data, &matrix, 16, &None)?;
        if let Some(colour) = &colour {
            fill(&mut data, colour, 3, &None)?;
        }
        let instances = Instances {
            buffer: self.gpu.device.create_buffer_init(&g::util::BufferInitDescriptor {
                label: Some("web instances"),
                contents: bytemuck::cast_slice(&data),
                usage: g::BufferUsages::VERTEX | g::BufferUsages::COPY_DST,
            }),
            data,
            coloured: colour.is_some(),
            morph,
            count: record.count,
            sphere: record.sphere,
        };
        self.instances.insert(record.id, instances);
        Ok(())
    }

    fn load_texture(&mut self, record: &scn::Texture) -> Result<(), String> {
        // 올린 뒤 화소를 놓은 사진을 다른 텍스처가 또 쓰면 파일에서 다시 푼다.
        if let Some(i) = record.image.and_then(|id| self.images.get(&id))
            && i.path.is_some()
            && !self.pixels.contains_key(&i.id)
            && let Some(p) = texture::decode(i, &[], &self.public)?
        {
            self.pixels.insert(i.id, p);
        }
        let image = record.image.and_then(|id| self.images.get(&id).map(|i| (id, i)));
        let view = match image {
            Some((_, i)) if i.target.is_some() => self
                .targets
                .get(&i.target.unwrap())
                .map(|t| t.texture.create_view(&Default::default()))
                .ok_or("렌더 타깃 텍스처")?,
            Some((id, _)) if self.pixels.contains_key(&id) => texture::upload(
                &self.gpu.device,
                &self.gpu.queue,
                &mut self.mipper,
                &self.pixels[&id],
                record,
            )
            .create_view(&Default::default()),
            _ => self.blank.flat.clone(),
        };
        self.textures.insert(
            record.id,
            Texture {
                view,
                sampler: texture::sampler(&self.gpu.device, record),
                channel: record.channel,
                matrix: record.matrix,
            },
        );
        Ok(())
    }

    fn load_target(&mut self, t: &scn::Target) {
        let cube = t.kind == "cube";
        let format = if t.scalar == "u8" {
            g::TextureFormat::Rgba8Unorm
        } else {
            HDR
        };
        let texture = self.gpu.device.create_texture(&g::TextureDescriptor {
            label: Some("web target"),
            size: g::Extent3d {
                width: t.width.max(1),
                height: t.height.max(1),
                depth_or_array_layers: if cube { 6 } else { 1 },
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format,
            usage: g::TextureUsages::RENDER_ATTACHMENT
                | g::TextureUsages::TEXTURE_BINDING
                | g::TextureUsages::COPY_SRC
                | g::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.targets.insert(
            t.id,
            Target {
                texture,
                format,
                cube,
                size: [t.width, t.height],
            },
        );
    }

    /// 지난 묶음에서 없어진 레코드를 지운다. 웹은 한 번 찍은 프로브 타깃을 같은
    /// 프레임에 해제하므로, 그 묶음을 그린 뒤에 지워야 한다.
    fn sweep(&mut self) {
        let r = std::mem::take(&mut self.removed);
        r.geometry.iter().for_each(|i| drop(self.geometry.remove(i)));
        r.instances.iter().for_each(|i| drop(self.instances.remove(i)));
        r.image.iter().for_each(|i| {
            self.images.remove(i);
            self.pixels.remove(i);
            self.canvases.remove(*i);
        });
        r.texture.iter().for_each(|i| {
            self.textures.remove(i);
            self.samplers.remove(i);
            self.skies.remove(i);
        });
        r.target.iter().for_each(|i| drop(self.targets.remove(i)));
        r.probe.iter().for_each(|i| {
            self.probes.remove(i);
            self.environments.remove(i);
        });
        r.material.iter().for_each(|i| drop(self.materials.remove(i)));
        r.draw.iter().for_each(|i| drop(self.draws.remove(i)));
        let lists = [&r.geometry, &r.instances, &r.texture, &r.target, &r.probe, &r.material, &r.draw];
        if lists.iter().any(|l| !l.is_empty()) {
            self.prepared.clear();
            self.binds.clear();
        }
    }

    /// 묶음을 적용한다. 첫 묶음이면 이전 장면을 비운다.
    pub fn apply(&mut self, data: &[u8]) -> Result<(), String> {
        let (b, blob) = Bundle::read(data)?;
        self.failures.clear();
        self.sweep();
        if b.full {
            self.geometry.clear();
            self.instances.clear();
            self.images.clear();
            self.pixels.clear();
            self.canvases.clear();
            self.samplers.clear();
            self.textures.clear();
            self.targets.clear();
            self.probes.clear();
            self.environments.clear();
            self.skies.clear();
            self.programs.clear();
            self.materials.clear();
            self.uniforms.clear();
            self.blocks.clear();
            self.draws.clear();
            self.lists.clear();
            self.shadows.clear();
        }
        let resources = !(b.geometry.is_empty()
            && b.instances.is_empty()
            && b.image.is_empty()
            && b.texture.is_empty()
            && b.target.is_empty()
            && b.material.is_empty()
            && b.draw.is_empty()
            && b.probe.is_empty());
        for r in &b.geometry {
            let geometry = self
                .load_geometry(r, blob)
                .map_err(|e| format!("형상 {}: {e}", r.id))?;
            self.geometry.insert(r.id, geometry);
        }
        for r in &b.instances {
            self.load_instances(r, blob)
                .map_err(|e| format!("인스턴스 {}: {e}", r.id))?;
        }
        for t in &b.target {
            self.load_target(t);
        }
        // 사진 해독이 준비 시간의 대부분이라 나눠서 푼다.
        let public = &self.public;
        let decoded: Vec<_> = std::thread::scope(|s| {
            let parts = b.image.len().div_ceil(8).max(1);
            let workers: Vec<_> = b
                .image
                .chunks(parts)
                .map(|part| {
                    s.spawn(move || {
                        part.iter()
                            .map(|i| (i.id, texture::decode(i, blob, public)))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            workers.into_iter().flat_map(|w| w.join().expect("image decoder")).collect()
        });
        for (id, pixels) in decoded {
            match pixels? {
                Some(p) => self.pixels.insert(id, p),
                None => self.pixels.remove(&id),
            };
        }
        // 캔버스는 사진과 다른 캔버스를 쓸 수 있어 사진을 푼 뒤 온 순서대로 그린다.
        let drawn = |i: &&scn::Image| i.kind == "canvas" && i.pixels.is_none();
        if !self.replays && b.image.iter().any(|i| drawn(&i)) {
            self.replays = true;
            // 지금까지 놓은 사진도 이 캔버스들이 그릴 수 있다.
            for i in self.images.values().filter(|i| i.path.is_some()) {
                if !self.pixels.contains_key(&i.id)
                    && let Some(p) = texture::decode(i, &[], &self.public)?
                {
                    self.pixels.insert(i.id, p);
                }
            }
        }
        for i in b.image.iter().filter(drawn) {
            match self.canvases.draw(i, &self.pixels, blob) {
                Ok(p) => {
                    self.pixels.insert(i.id, p);
                }
                Err(e) => self.fail(format!("캔버스: {e}")),
            }
        }
        let changed: HashSet<u32> = b.image.iter().map(|i| i.id).collect();
        for i in &b.image {
            let record = scn::Image {
                ops: vec![],
                ..i.clone()
            };
            self.images.insert(i.id, record);
        }
        for t in &b.texture {
            self.samplers.insert(t.id, t.clone());
        }
        let fresh: HashSet<u32> = b.texture.iter().map(|t| t.id).collect();
        let stale: Vec<_> = self
            .samplers
            .values()
            .filter(|t| fresh.contains(&t.id) || t.image.is_some_and(|i| changed.contains(&i)))
            .cloned()
            .collect();
        for t in &stale {
            self.load_texture(t)
                .map_err(|e| format!("텍스처 {}: {e}", t.id))?;
            self.skies.remove(&t.id);
        }
        // 사진은 파일에서 다시 풀 수 있으므로 GPU에 올린 뒤 화소를 놓는다.
        // 명령만 온 캔버스가 있으면 나중에도 사진을 그릴 수 있어 그대로 둔다.
        if !self.replays {
            let images = &self.images;
            self.pixels
                .retain(|id, p| p.half || images.get(id).is_none_or(|i| i.path.is_none()));
        }
        for p in b.probe {
            self.environments.remove(&p.id);
            self.probes.insert(p.id, p);
        }
        for p in b.program {
            let origin = hash(&[&p.vertex, &p.fragment]);
            let source = Source {
                vertex: p.vertex,
                fragment: p.fragment,
                defines: Default::default(),
            };
            self.programs.insert(p.id, (origin, source));
        }
        for m in b.material {
            self.materials.insert(m.id, m);
        }
        for d in b.draw {
            self.draws.insert(d.id, Arc::new(d));
        }
        if let Some(m) = &b.moves {
            let ids = m.ids.integers(blob)?;
            let world = m.world.bytes(blob)?;
            for (id, w) in ids.iter().zip(world.chunks_exact(128)) {
                if let Some(d) = self.draws.get_mut(id) {
                    let v: Vec<f64> = w.as_chunks().0.iter().map(|b| f64::from_le_bytes(*b)).collect();
                    Arc::make_mut(d).world = DMat4::from_cols_slice(&v);
                }
            }
        }
        self.removed = b.removed;
        let mut passes = b.pass;
        for p in &mut passes {
            let key = (
                p.name.clone(),
                p.target.as_ref().map_or(0, |t| t.face),
                p.target.as_ref().and_then(|t| t.scissor),
            );
            if let Some(a) = &p.draws {
                self.lists.insert(key.clone(), a.integers(blob)?);
                // 생략된 목록은 이름과 면만 같은 직전 목록을 가리킨다.
                self.lists.insert((key.0.clone(), key.1, None), a.integers(blob)?);
            }
            let last = self.lists.get(&(key.0, key.1, None));
            p.list = last.cloned().unwrap_or_default();
        }
        // 웹은 낮은 화질에서 shadowMap.enabled를 끈다.
        if b.frame.quality == "low" {
            for light in passes.iter_mut().flat_map(|p| &mut p.lights) {
                light.shadow = None;
            }
        }
        // 화면이 묶음보다 느리면 그리지 못한 반사·CCTV 패스를 잃지 않게 앞에 남긴다.
        if !self.drawn && !b.full {
            let place = |p: &Pass| {
                let t = p.target.as_ref()?;
                Some((t.id, t.face, t.viewport.map(|v| v.map(f32::to_bits))))
            };
            let renewed: HashSet<_> = passes.iter().filter_map(place).collect();
            let mut kept: Vec<_> = std::mem::take(&mut self.passes)
                .into_iter()
                .filter(|p| place(p).is_some_and(|k| !renewed.contains(&k)))
                .collect();
            kept.append(&mut passes);
            passes = kept;
        }
        self.drawn = false;
        self.passes = passes;
        self.frame = b.frame;
        if resources || b.full {
            self.prepared.clear();
            self.binds.clear();
            self.uniforms.clear();
            self.blocks.clear();
        }
        Ok(())
    }

    fn material_values(&self, m: &scn::Material) -> Values {
        let sign = if m.side == "back" { -1. } else { 1. };
        let mut out = Values::new();
        let mut set = |name: &str, v: Vec<f64>| {
            out.insert(name.into(), v);
        };
        set("diffuse", m.color.to_vec());
        set("emissive", m.emissive.map(|v| v * m.emissive_intensity).to_vec());
        set("roughness", vec![m.roughness]);
        set("metalness", vec![m.metalness]);
        set("opacity", vec![m.opacity]);
        set("alphaTest", vec![m.alpha_test]);
        set("bumpScale", vec![m.bump_scale * sign]);
        set("normalScale", m.normal_scale.unwrap_or([1.; 2]).map(|v| v * sign).to_vec());
        set("aoMapIntensity", vec![m.ao_map_intensity]);
        set("lightMapIntensity", vec![1.]);
        set("reflectivity", vec![1.]);
        set("refractionRatio", vec![0.98]);
        set("ior", vec![1.5]);
        set("size", vec![m.size]);
        set("scale", vec![self.drawing[1] as f64 * 0.5]);
        for (name, id) in &m.maps {
            if let Some(t) = self.textures.get(id) {
                set(&format!("{name}Transform"), t.matrix.to_vec());
                if name == "map" {
                    set("uvTransform", t.matrix.to_vec());
                }
            }
        }
        for (name, v) in &m.uniforms {
            let mut data = vec![];
            flatten(v, &mut data);
            if !data.is_empty() {
                set(name, data);
            }
        }
        out
    }

    fn material_texture(&self, m: &scn::Material, name: &str) -> Option<&Texture> {
        let id = m.maps.get(name).copied().or_else(|| {
            m.uniforms.get(name).and_then(texture_id).or_else(|| {
                // `tex_2`는 텍스처 배열 유니폼의 원소다.
                let (base, k) = name.rsplit_once('_')?;
                texture_id(m.uniforms.get(base)?.get(k.parse::<usize>().ok()?)?)
            })
        })?;
        self.textures.get(&id)
    }

    fn class(&mut self, c: &Context) -> u32 {
        let key = (c.output, c.lights, c.fog, c.reach);
        let at = self.classes.iter().position(|k| *k == key);
        at.unwrap_or_else(|| {
            self.classes.push(key);
            self.classes.len() - 1
        }) as u32
    }

    fn fail(&mut self, reason: String) {
        if !self.failures.contains_key(&reason) {
            eprintln!("웹 장면: {reason}");
        }
        *self.failures.entry(reason).or_default() += 1;
    }

    /// 물체와 재질의 조합에 맞는 프로그램과 파이프라인.
    fn prepare(&mut self, c: &Context, d: &scn::Draw, m: &scn::Material, slot: Slot) -> Result<Prepared, String> {
        let geometry = self.geometry.get(&d.geometry).ok_or("형상이 없습니다.")?;
        let instances = d.instances.map(|i| self.instances.get(&i).ok_or("인스턴스가 없습니다."));
        let instances = instances.transpose()?;
        let shadow = c.output.color.is_none();
        let lit = ["Standard", "Physical", "Lambert", "Phong"].iter().any(|k| m.kind.contains(k));
        let has = |name: &str| geometry.attributes.contains_key(name);
        let masked = m.alpha_test > 0.;
        let side = ["front", "back", "double"][slot.side as usize];
        let maps = m
            .maps
            .iter()
            .filter(|(name, _)| !shadow || masked && matches!(name.as_str(), "map" | "alphaMap"))
            .map(|(name, id)| (name.clone(), self.textures.get(id).map_or(0, |t| t.channel)))
            .collect();
        let alphas = m.vertex_colors && geometry.attributes.get("color") == Some(&4);
        // 따로 지정한 깊이 재질이 없으면 고친 재질도 기본 깊이 재질로 던진다.
        let own = !shadow || m.kind == "MeshDepthMaterial";
        let custom = m.program.filter(|_| own).and_then(|p| self.programs.get(&p));
        let params = Params {
            kind: if shadow { "MeshDepthMaterial".into() } else { m.kind.clone() },
            name: String::new(),
            instancing: instances.is_some(),
            instance_color: !shadow && instances.is_some_and(|i| i.coloured),
            instance_morph: instances.is_some_and(|i| i.morph.is_some()),
            fog: c.fog && m.fog && !shadow,
            environment: if lit && !shadow { c.reach } else { None },
            maps,
            normals: has("normal"),
            colors: m.vertex_colors && !shadow,
            alphas: alphas && !shadow,
            flat: !shadow && (m.flat_shading || lit && !has("normal") && !m.maps.contains_key("normalMap")),
            morph: geometry.morph.as_ref().map(|m| (m.count, m.stride)),
            double: side == "double",
            flip: side == "back",
            shadows: !shadow && c.lights.directional_shadows + c.lights.spot_shadows > 0,
            alpha_test: masked,
            opaque: !m.transparent && m.blending == "normal",
            points_uv: d.kind == "points" && has("uv") && m.maps.contains_key("map"),
            size_attenuation: m.size_attenuation,
            depth_packing: shadow.then_some(3200),
            srgb_output: false,
            lights: c.lights,
        };
        let (origin, mut source) = match custom {
            Some((origin, source)) => (*origin, source.clone()),
            None => (
                0,
                LIBRARY
                    .library
                    .get(&params.kind)
                    .cloned()
                    .ok_or_else(|| format!("지원하지 않는 재질 {}", params.kind))?,
            ),
        };
        if own {
            source.defines.extend(m.defines.clone());
        }
        let topology = match d.kind.as_str() {
            "mesh" | "points" => g::PrimitiveTopology::TriangleList,
            "segments" => g::PrimitiveTopology::LineList,
            "line" => g::PrimitiveTopology::LineStrip,
            other => return Err(format!("그리지 않는 종류 {other}")),
        };
        let defines = serde_json::to_string(&source.defines).unwrap();
        let origin = hash(&[&origin.to_string(), &defines]);
        let shader = self.gpu.shader(&params, if own { &m.key } else { "" }, origin, &source)?;
        let geometry = &self.geometry[&d.geometry];
        let inputs = self.gpu.shaders[shader]
            .program
            .attributes
            .iter()
            .map(|a| {
                let points = d.kind == "points";
                let plain = Input {
                    components: 4,
                    stride: 0,
                    offset: 0,
                    instanced: false,
                    from: From::Own,
                };
                let placed = Input {
                    components: 3,
                    stride: size_of::<Placed>() as u32,
                    instanced: true,
                    from: From::Instance,
                    ..plain
                };
                let name = a.name.as_str();
                match name {
                    "instanceMatrix" => return placed,
                    "instanceColor" => return Input { offset: 48, ..placed },
                    _ => {}
                }
                if let Some(s) = geometry.streams.get(name) {
                    return Input {
                        components: s.components,
                        stride: s.components * 4,
                        instanced: s.instanced || points,
                        ..plain
                    };
                }
                let fixed = WOVEN.iter().find(|w| w.0 == name);
                fixed.map_or(plain, |(_, at, size)| Input {
                    components: *size as u32,
                    stride: WOVEN_STRIDE as u32 * 4,
                    offset: *at as u32 * 4,
                    instanced: points,
                    from: From::Vertex,
                })
            })
            .collect();
        // 세로를 뒤집어 그리므로 WebGL의 반시계 앞면이 시계 방향이 된다.
        let flipped = (side == "back") != slot.mirrored;
        let pipeline = self.gpu.pipeline(State {
            shader,
            inputs,
            topology,
            front: if flipped { g::FrontFace::Ccw } else { g::FrontFace::Cw },
            cull: (side != "double").then_some(g::Face::Back),
            depth: Some(if shadow {
                (true, g::CompareFunction::LessEqual)
            } else {
                (
                    m.depth_write && m.depth_test,
                    if m.depth_test {
                        compare(m.depth_func.as_deref())
                    } else {
                        g::CompareFunction::Always
                    },
                )
            }),
            bias: match m.polygon_offset {
                Some([factor, units]) if !shadow => (units as i32, (factor as f32).to_bits()),
                _ => (0, 0),
            },
            blend: if shadow { None } else { blend(m) },
            writes: if m.color_write {
                g::ColorWrites::ALL
            } else {
                g::ColorWrites::empty()
            },
            color: c.output.color,
            samples: c.output.samples,
            fragment: !shadow || masked || custom_discards(&source, &m.kind),
        });
        Ok(Prepared { shader, pipeline })
    }

    fn item(&mut self, c: &mut Context, arena: &mut Arena, materials: &mut HashMap<(usize, u32), u32>, class: u32, d: &scn::Draw, material: u32, side: u8) -> Option<Item> {
        let slot = Slot {
            draw: d.id,
            material,
            class,
            side,
            mirrored: d.world.determinant() < 0.,
        };
        let ready = match self.prepared.get(&slot) {
            Some(p) => p.clone(),
            None => {
                let m = self.materials.get(&material).cloned();
                let made = m
                    .ok_or_else(|| "재질이 없습니다.".to_string())
                    .and_then(|m| {
                        self.prepare(c, d, &m, slot)
                            .map_err(|e| format!("{} {}: {}", m.kind, m.key, e.lines().take(3).collect::<Vec<_>>().join(" ")))
                    });
                let made = made.map_err(|e| self.fail(e)).ok();
                self.prepared.insert(slot, made.clone());
                made
            }
        }?;
        let geometry = &self.geometry[&d.geometry];
        let instances = d.instances.and_then(|i| self.instances.get(&i));
        let copies = match instances {
            Some(i) => i.count,
            None => geometry.instances.unwrap_or(1),
        };
        let total = geometry.index.as_ref().map_or(geometry.vertices, |i| i.1);
        let (a, n) = geometry.range;
        let end = n.map_or(total, |n| (a + n).min(total));
        let range = match d.range {
            Some((s, n)) => (s.max(a), n.map_or(end, |n| (s + n).min(end))),
            None => (a, end),
        };
        if copies == 0 || range.0 >= range.1 {
            return None;
        }
        let shader = &self.gpu.shaders[ready.shader];
        let frame = *c
            .blocks
            .entry(ready.shader)
            .or_insert_with(|| arena.push(&shader.block(0, &|name| c.values.get(name).cloned())));
        let mine = *materials.entry((ready.shader, material)).or_insert_with(|| {
            let uniforms = &self.uniforms[&material];
            let block = self
                .blocks
                .entry((ready.shader, material))
                .or_insert_with(|| shader.block(1, &|name| uniforms.get(name).cloned()));
            arena.push(block)
        });
        let model = c.view * d.world;
        let morph = geometry.morph.as_ref();
        let mut object = vec![0; shader.program.blocks[2].size as usize];
        for (kind, slot) in &shader.objects {
            match kind {
                Object::Model => write(&mut object, slot, &d.world.to_cols_array()),
                Object::ModelView => write(&mut object, slot, &model.to_cols_array()),
                Object::Normal => {
                    let m = DMat3::from_mat4(model);
                    if m.determinant() != 0. {
                        write(&mut object, slot, &m.inverse().transpose().to_cols_array());
                    }
                }
                Object::Receive => write(&mut object, slot, &[d.receive as u8 as f64]),
                Object::Influences => write(&mut object, slot, d.morph.as_deref().unwrap_or(&[])),
                Object::BaseInfluence => {
                    let sum: f64 = d.morph.iter().flatten().sum();
                    let relative = morph.is_some_and(|m| m.relative);
                    write(&mut object, slot, &[if relative { 1. } else { 1. - sum }]);
                }
                Object::MorphSize => {
                    let size = morph.map_or([1, 1], |m| m.size);
                    write(&mut object, slot, &size.map(f64::from));
                }
            }
        }
        let offsets = [frame, mine, arena.push(&object)];
        Some(Item {
            pipeline: ready.pipeline,
            shader: ready.shader,
            offsets,
            keys: [
                c.environment.map_or(0, |e| e as u64 + 1),
                material as u64,
                match (morph, instances.and_then(|i| i.morph.as_ref())) {
                    (None, None) => 0,
                    _ => (d.instances.unwrap_or(0) as u64) << 32 | d.geometry as u64 + 1,
                },
            ],
            geometry: d.geometry,
            instances: d.instances,
            range,
            copies,
        })
    }

    fn sphere(&self, d: &scn::Draw) -> Option<[f64; 4]> {
        let instances = d.instances.and_then(|i| self.instances.get(&i));
        instances
            .and_then(|i| i.sphere)
            .or_else(|| self.geometry.get(&d.geometry)?.sphere)
    }

    /// `projectObject`와 렌더 목록 정렬.
    fn visible(&self, list: &[u32], camera: &DMat4) -> [Vec<u32>; 2] {
        let frustum = Frustum::new(*camera);
        let mut out = [vec![], vec![]];
        for id in list {
            let Some(d) = self.draws.get(id) else {
                continue;
            };
            let sphere = self.sphere(d);
            if d.culled && sphere.is_some_and(|s| !frustum.sees(s, &d.world)) {
                continue;
            }
            let Some(m) = self.materials.get(&d.material) else {
                continue;
            };
            let s = sphere.unwrap_or([0.; 4]);
            let z = (*camera * d.world * DVec4::new(s[0], s[1], s[2], 1.)).z;
            let variant = d.instances.is_some();
            out[m.transparent as usize].push((d.group, d.order, d.material, variant, z, d.object, *id));
        }
        let [mut solid, mut clear] = out;
        solid.sort_by(|a, b| {
            (a.0.total_cmp(&b.0))
                .then(a.1.total_cmp(&b.1))
                .then(a.2.cmp(&b.2))
                .then(a.3.cmp(&b.3))
                .then(a.4.total_cmp(&b.4))
                .then(a.5.cmp(&b.5))
        });
        clear.sort_by(|a, b| {
            (a.0.total_cmp(&b.0))
                .then(a.1.total_cmp(&b.1))
                .then(b.4.total_cmp(&a.4))
                .then(a.5.cmp(&b.5))
        });
        [solid, clear].map(|l| l.into_iter().map(|e| e.6).collect())
    }

    fn environment(&mut self, encoder: &mut g::CommandEncoder, id: u32) -> Option<(u32, u32)> {
        if !self.environments.contains_key(&id) {
            let probe = self.probes.get(&id)?.clone();
            let made = match probe.kind.as_str() {
                "equirect" => {
                    let image = probe.image?;
                    let pixels = self.pixels.get(&image)?;
                    let width = pixels.width;
                    let record = scn::Texture {
                        id: 0,
                        image: Some(image),
                        color_space: "linear".into(),
                        wrap: ["clamp".into(), "clamp".into()],
                        mag: "linear".into(),
                        min: "linear".into(),
                        anisotropy: 1,
                        flip_y: true,
                        mipmaps: false,
                        premultiply: false,
                        channel: 0,
                        matrix: [1., 0., 0., 0., 1., 0., 0., 0., 1.],
                    };
                    let source = texture::upload(&self.gpu.device, &self.gpu.queue, &mut self.mipper, pixels, &record);
                    let view = source.create_view(&Default::default());
                    self.filters.panorama(&mut self.gpu, encoder, &view, width)
                }
                "cube" => {
                    let t = self.targets.get(&probe.target?)?;
                    let view = Filters::view(&t.texture);
                    self.filters.cubemap(&mut self.gpu, encoder, &view, t.size[0])
                }
                "blend" => {
                    let (base, station) = (probe.base?, probe.station?);
                    self.environment(encoder, base)?;
                    self.environment(encoder, station)?;
                    let (a, b) = (&self.environments[&base], &self.environments[&station]);
                    if probe.weight <= 0. {
                        a.share()
                    } else if probe.weight >= 1. {
                        b.share()
                    } else {
                        self.filters.blend(&mut self.gpu, encoder, a, b, probe.weight, probe.yaw)
                    }
                }
                _ => return None,
            };
            self.environments.insert(id, made);
        }
        let e = &self.environments[&id];
        Some((e.lods - 1, e.size))
    }

    fn bind(&mut self, item: &Item, shadows: &[(String, u32)]) {
        for k in 0..3u8 {
            let key = (item.shader, k, item.keys[k as usize]);
            if self.binds.contains_key(&key) {
                continue;
            }
            let shader = &self.gpu.shaders[item.shader];
            let material = self.materials.get(&(item.keys[1] as u32));
            let group = shader.bind(&self.gpu.device, k as usize, &self.uniform, &|t| {
                let blank = &self.blank;
                match t.dimension {
                    Dimension::Shadow => {
                        let map = shadows.iter().find(|(name, _)| *name == t.name);
                        let view = map.and_then(|(_, id)| self.shadows.get(id)).map(|s| &s.1);
                        (view.unwrap_or(&blank.depth), &blank.compare)
                    }
                    Dimension::Cube => {
                        let id = (item.keys[0] as u32).wrapping_sub(1);
                        let view = self.environments.get(&id).map(|e| &e.view);
                        (view.unwrap_or(&blank.cube), &self.filters.smooth)
                    }
                    Dimension::Array => {
                        let view = self.geometry.get(&item.geometry).and_then(|g| g.morph.as_ref());
                        (view.map_or(&blank.array, |m| &m.view), &blank.sampler)
                    }
                    Dimension::D2 => match t.name.as_str() {
                        "dfgLUT" => (&blank.dfg, &blank.sampler),
                        "morphTexture" => {
                            let view = item.instances.and_then(|i| self.instances[&i].morph.as_ref());
                            (view.unwrap_or(&blank.flat), &blank.sampler)
                        }
                        name => material
                            .and_then(|m| self.material_texture(m, name))
                            .map_or((&blank.flat, &blank.sampler), |t| (&t.view, &t.sampler)),
                    },
                }
            });
            self.binds.insert(key, group);
        }
    }

    fn encode(&self, pass: &mut g::RenderPass, items: &[Item]) {
        let mut pipeline = usize::MAX;
        // 직전 그리기와 같은 바인딩은 다시 걸지 않는다.
        let mut bound: [Option<(usize, u64, u32)>; 3] = [None; 3];
        let mut buffers: Vec<&g::Buffer> = vec![];
        let mut index: Option<&g::Buffer> = None;
        for item in items {
            if item.pipeline != pipeline {
                pipeline = item.pipeline;
                pass.set_pipeline(self.gpu.ready(pipeline));
            }
            let program = &self.gpu.shaders[item.shader].program;
            for k in 0..3usize {
                let now = (item.shader, item.keys[k], item.offsets[k]);
                if bound[k] == Some(now) {
                    continue;
                }
                bound[k] = Some(now);
                let group = &self.binds[&(item.shader, k as u8, item.keys[k])];
                let used = program.blocks[k].size > 0;
                let offset = [item.offsets[k]];
                pass.set_bind_group(k as u32, group, if used { &offset } else { &[] });
            }
            let geometry = &self.geometry[&item.geometry];
            let instances = item.instances.map(|i| &self.instances[&i]);
            for (slot, name, from) in self.gpu.shaders[item.shader].slots(&self.gpu.inputs[pipeline]) {
                let buffer = match (from, instances) {
                    (From::Vertex, _) => &geometry.woven,
                    (From::Instance, Some(i)) => &i.buffer,
                    _ => geometry.streams.get(name).map_or(&self.blank.vertices, |s| &s.buffer),
                };
                if buffers.get(slot) != Some(&buffer) {
                    pass.set_vertex_buffer(slot as u32, buffer.slice(..));
                    buffers.resize(buffers.len().max(slot + 1), &self.blank.vertices);
                    buffers[slot] = buffer;
                }
            }
            let (a, b) = item.range;
            if program.points {
                pass.draw(0..6, a..b);
            } else if let Some((buffer, _)) = &geometry.index {
                if index != Some(buffer) {
                    pass.set_index_buffer(buffer.slice(..), g::IndexFormat::Uint32);
                    index = Some(buffer);
                }
                pass.draw_indexed(a..b, 0, 0..item.copies);
            } else {
                pass.draw(a..b, 0..item.copies);
            }
        }
    }

    fn pass_values(p: &Pass) -> (Values, Lights) {
        let c = &p.camera;
        let (mut out, lights) = light_values(&p.lights, &c.view);
        let mut set = |name: &str, v: Vec<f64>| {
            out.insert(name.into(), v);
        };
        set("projectionMatrix", c.projection.to_cols_array().to_vec());
        set("viewMatrix", c.view.to_cols_array().to_vec());
        set("cameraPosition", c.world.w_axis.truncate().to_array().to_vec());
        set("envMapIntensity", vec![p.environment_intensity]);
        set("envMapRotation", rotation(p.environment_rotation));
        set("toneMappingExposure", vec![1.]);
        if let Some(f) = &p.fog {
            set("fogColor", f.color.to_vec());
            set("fogDensity", vec![f.density]);
        }
        (out, lights)
    }

    fn scene_items(&mut self, encoder: &mut g::CommandEncoder, arena: &mut Arena, materials: &mut HashMap<(usize, u32), u32>, p: &Pass, output: Output) -> Vec<Item> {
        let (values, lights) = Self::pass_values(p);
        let mut values = values;
        let size = match p.target.as_ref().and_then(|t| t.viewport) {
            Some([.., w, h]) => [w as f64, h as f64],
            None => self.drawing.map(f64::from),
        };
        values.insert("web_viewport".into(), size.to_vec());
        let reach = p.environment.and_then(|id| self.environment(encoder, id));
        let mut c = Context {
            values,
            view: p.camera.view,
            lights,
            fog: p.fog.is_some(),
            environment: p.environment.filter(|_| reach.is_some()),
            reach,
            output,
            blocks: HashMap::new(),
        };
        let class = self.class(&c);
        let [solid, clear] = self.visible(&p.list, &(p.camera.projection * p.camera.view));
        let mut items = vec![];
        for id in solid.into_iter().chain(clear) {
            let d = self.draws[&id].clone();
            let m = &self.materials[&d.material];
            let two = m.transparent && m.side == "double" && !m.force_single_pass;
            let sides: &[u8] = match m.side.as_str() {
                _ if two => &[1, 0],
                "front" => &[0],
                "back" => &[1],
                _ => &[2],
            };
            for side in sides {
                items.extend(self.item(&mut c, arena, materials, class, &d, d.material, *side));
            }
        }
        items
    }

    fn shadow_items(&mut self, arena: &mut Arena, materials: &mut HashMap<(usize, u32), u32>, list: &[u32], v: &ShadowView) -> Vec<Item> {
        let mut values = Values::new();
        values.insert("projectionMatrix".into(), v.projection.to_cols_array().to_vec());
        values.insert("viewMatrix".into(), v.view.to_cols_array().to_vec());
        let mut c = Context {
            values,
            view: v.view,
            lights: Lights::default(),
            fog: false,
            environment: None,
            reach: None,
            output: Output {
                color: None,
                samples: 1,
            },
            blocks: HashMap::new(),
        };
        let class = self.class(&c);
        let frustum = Frustum::new(v.projection * v.view);
        let mut items = vec![];
        for id in list {
            let Some(d) = self.draws.get(id) else {
                continue;
            };
            if !d.cast || d.culled && self.sphere(d).is_some_and(|s| !frustum.sees(s, &d.world)) {
                continue;
            }
            let Some(m) = self.materials.get(&d.material) else {
                continue;
            };
            let side = match m.shadow_side.as_deref() {
                Some("front") => 0,
                Some("back") => 1,
                Some(_) => 2,
                // 앞면 재질은 뒷면을 던져 자기 그림자를 줄인다.
                None => match m.side.as_str() {
                    "front" => 1,
                    "back" => 0,
                    _ => 2,
                },
            };
            let (d, material) = (d.clone(), d.depth.unwrap_or(d.material));
            items.extend(self.item(&mut c, arena, materials, class, &d, material, side));
        }
        items.sort_by_key(|i| (i.pipeline, i.keys[1]));
        items
    }

    fn sky(&mut self, encoder: &mut g::CommandEncoder, id: u32) -> Option<()> {
        if self.skies.contains_key(&id) {
            return Some(());
        }
        let image = self.samplers.get(&id)?.image?;
        let height = self.pixels.get(&image)?.height;
        let view = self.textures.get(&id)?.view.clone();
        let cube = self.filters.sky(&mut self.gpu, encoder, &view, height);
        self.skies.insert(id, cube);
        Some(())
    }

    /// `WebGLBackground`의 상자. 장면보다 먼저, 깊이 없이 그린다.
    fn background(&mut self, pass: &mut g::RenderPass, p: &Pass, id: u32, output: Output) {
        let params = Params {
            kind: "BackgroundCubeMaterial".into(),
            flip: true,
            ..Default::default()
        };
        let source = &LIBRARY.library["BackgroundCubeMaterial"];
        let shader = self.gpu.shader(&params, "", 0, source).unwrap_or_else(|e| panic!("{e}"));
        let inputs = self.gpu.shaders[shader]
            .program
            .attributes
            .iter()
            .map(|_| Input {
                components: 3,
                stride: 20,
                offset: 0,
                instanced: false,
                from: From::Own,
            })
            .collect();
        let pipeline = self.gpu.pipeline(State {
            shader,
            inputs,
            topology: g::PrimitiveTopology::TriangleList,
            front: g::FrontFace::Cw,
            cull: None,
            depth: Some((false, g::CompareFunction::Always)),
            bias: (0, 0),
            blend: None,
            writes: g::ColorWrites::ALL,
            color: output.color,
            samples: output.samples,
            fragment: true,
        });
        let world = DMat4::from_translation(p.camera.world.w_axis.truncate());
        // 상자는 카메라를 따라다니므로 시점 행렬의 이동이 사라진다.
        let model = DMat4::from_mat3(DMat3::from_mat4(p.camera.view));
        let values = |name: &str| {
            Some(match name {
                "modelMatrix" => world.to_cols_array().to_vec(),
                "modelViewMatrix" => model.to_cols_array().to_vec(),
                "viewMatrix" => p.camera.view.to_cols_array().to_vec(),
                "projectionMatrix" => p.camera.projection.to_cols_array().to_vec(),
                "backgroundIntensity" => vec![p.background_intensity],
                "backgroundRotation" => rotation(p.background_rotation),
                _ => return None,
            })
        };
        self.gpu.compile();
        let shader = &self.gpu.shaders[shader];
        pass.set_pipeline(self.gpu.ready(pipeline));
        for k in 0..3 {
            let mut data = shader.block(k, &values);
            data.resize(data.len().max(16), 0);
            let buffer = self.gpu.device.create_buffer_init(&g::util::BufferInitDescriptor {
                label: Some("sky"),
                contents: &data,
                usage: g::BufferUsages::UNIFORM,
            });
            let group = shader.bind(&self.gpu.device, k, &buffer, &|_| (&self.skies[&id], &self.blank.sampler));
            let used = shader.program.blocks[k].size > 0;
            pass.set_bind_group(k as u32, &group, if used { &[0] } else { &[] });
        }
        pass.set_vertex_buffer(0, self.gpu.cube().slice(..));
        pass.draw(0..36, 0..1);
    }

    /// 마지막 묶음이 바라는 화면 크기(웹 캔버스의 화소 수).
    pub fn size(&self) -> [u32; 2] {
        self.frame.size
    }

    /// 마지막 묶음의 패스를 모두 그린다. 결과는 [`Self::output`]에 남는다.
    pub fn render(&mut self, size: [u32; 2]) -> Stats {
        let inner = self.frame.size;
        let ratio = |s: [u32; 2]| s[0] as f64 / s[1] as f64;
        // 크기를 정하지 않은 묶음이나 비율이 다른 출력은 출력 크기 그대로 그린다.
        let inner = if inner[0] > 0 && inner[1] > 0 && (ratio(inner) / ratio(size) - 1.).abs() < 0.02 {
            inner
        } else {
            size
        };
        self.samples = if self.frame.quality == "low" { 1 } else { 4 };
        let stale = |f: &Film| (f.size, f.shown, f.samples) != (inner, size, self.samples);
        if self.film.as_ref().is_none_or(stale) {
            self.film = Some(Film::new(&self.gpu.device, inner, size, self.samples));
        }
        if self.drawing != inner {
            // 점 크기가 그리는 높이를 따른다.
            self.drawing = inner;
            self.uniforms.clear();
            self.blocks.clear();
        }
        let ids: Vec<_> = self.materials.keys().copied().collect();
        for id in ids {
            if !self.uniforms.contains_key(&id) {
                let values = self.material_values(&self.materials[&id]);
                self.uniforms.insert(id, values);
            }
        }
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        let mut arena = Arena::default();
        let mut materials = HashMap::new();
        let passes = std::mem::take(&mut self.passes);

        // 그림자 지도는 본 화면의 조명으로 한 번 만든다. 웹에서 먼저 도는 반사와
        // CCTV 패스는 직전 지도를 쓰는데, 정지 화면에서는 두 지도가 같다.
        let mut maps = vec![];
        let mut shadow_jobs = vec![];
        if let Some(main) = passes.iter().rev().find(|p| p.shadows) {
            let (mut directional, mut spot) = (0, 0);
            for l in ordered(&main.lights) {
                let Some(s) = &l.shadow else {
                    continue;
                };
                let (name, k) = if l.kind == "spot" {
                    ("spotShadowMap", &mut spot)
                } else {
                    ("directionalShadowMap", &mut directional)
                };
                maps.push((format!("{name}_{k}"), l.id));
                *k += 1;
                let size = g::Extent3d {
                    width: s.size[0],
                    height: s.size[1],
                    depth_or_array_layers: 1,
                };
                if self.shadows.get(&l.id).is_none_or(|(t, _)| t.size() != size) {
                    let texture = self.gpu.device.create_texture(&g::TextureDescriptor {
                        label: Some("web shadow"),
                        size,
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: g::TextureDimension::D2,
                        format: DEPTH,
                        usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                    });
                    let view = texture.create_view(&Default::default());
                    self.shadows.insert(l.id, (texture, view));
                    self.binds.clear();
                }
                let v = shadow_view(l, s);
                let items = self.shadow_items(&mut arena, &mut materials, &main.list, &v);
                shadow_jobs.push((l.id, items));
            }
        }
        self.gpu.compile();
        for (id, items) in &shadow_jobs {
            for item in items {
                self.bind(item, &maps);
            }
            let stamp = self.gpu.stamp("그림자");
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("web shadow"),
                depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                    view: &self.shadows[id].1,
                    depth_ops: Some(g::Operations {
                        load: g::LoadOp::Clear(1.),
                        store: g::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: stamp.as_ref().map(Stamp::writes),
                ..Default::default()
            });
            self.encode(&mut pass, items);
        }

        let mut stats = Stats {
            draws: 0,
            triangles: 0,
            skipped: BTreeMap::new(),
        };
        for p in passes.iter().filter(|p| !self.drawn || p.target.is_none()).collect::<Vec<_>>() {
            self.run(&mut encoder, &mut arena, &mut materials, p, &maps, &mut stats);
        }
        assert!(
            arena.data.len() as u64 <= Arena::LIMIT,
            "유니폼 {}MB가 한도를 넘었습니다.",
            arena.data.len() >> 20
        );
        self.gpu.queue.write_buffer(&self.uniform, 0, &arena.data);
        if let Some(main) = passes.last() {
            let film = self.film.take().unwrap();
            film.develop(&mut self.gpu, &mut encoder, &self.frame, main.camera.near, main.camera.far);
            self.film = Some(film);
        }
        self.passes = passes;
        self.drawn = true;
        if let Some(p) = &self.gpu.profiler {
            p.resolve(&mut encoder);
        }
        self.gpu.queue.submit([encoder.finish()]);
        stats.skipped = self.failures.clone();
        stats
    }

    fn run(&mut self, encoder: &mut g::CommandEncoder, arena: &mut Arena, materials: &mut HashMap<(usize, u32), u32>, p: &Pass, maps: &[(String, u32)], stats: &mut Stats) {
        let target = p.target.as_ref().and_then(|t| Some((t, self.targets.get(&t.id)?)));
        if p.target.is_some() && target.is_none() {
            return;
        }
        let output = Output {
            color: Some(target.map_or(HDR, |(_, t)| t.format)),
            samples: if target.is_some() { 1 } else { self.samples },
        };
        // 타깃의 일부만 그리는 패스는 따로 그려 옮긴다. 시저 안만 지우는 것과 같다.
        let place = target.map(|(t, info)| {
            let v = t.viewport.unwrap_or([0., 0., info.size[0] as f32, info.size[1] as f32]);
            let v = v.map(|v| v as u32);
            let whole = v == [0, 0, info.size[0], info.size[1]];
            (v, whole, info.texture.clone(), t.face, info.cube, t.id)
        });
        let items = self.scene_items(encoder, arena, materials, p, output);
        self.gpu.compile();
        for item in &items {
            self.bind(item, maps);
        }
        if p.name == "main" {
            stats.draws = items.len();
            stats.triangles = items
                .iter()
                .map(|i| (i.range.1 - i.range.0) as u64 / 3 * i.copies as u64)
                .sum();
        }
        let sky = match &p.background {
            Some(Background::Texture { texture }) => self.sky(encoder, *texture).map(|_| *texture),
            _ => None,
        };
        let clear = match &p.background {
            Some(Background::Color { color }) => *color,
            _ => [0.; 3],
        };
        let film = self.film.take().unwrap();
        let mut scratch = None;
        let (colour, depth, resolve) = match &place {
            // 표본이 하나면 장면에 바로 그린다.
            None if film.samples == 1 => (film.scene.clone(), film.depth.clone(), None),
            None => (film.colour.clone(), film.depth.clone(), Some(film.scene.clone())),
            Some(([x, y, w, h], whole, texture, layer, ..)) => {
                let (w, h) = (&(w + x % 2), &(h + y % 2));
                let make = |format, usage| {
                    self.gpu.device.create_texture(&g::TextureDescriptor {
                        label: Some("web pass"),
                        size: g::Extent3d {
                            width: *w,
                            height: *h,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: g::TextureDimension::D2,
                        format,
                        usage: g::TextureUsages::RENDER_ATTACHMENT | usage,
                        view_formats: &[],
                    })
                };
                let depth = make(DEPTH, g::TextureUsages::empty()).create_view(&Default::default());
                let colour = if *whole {
                    texture.create_view(&g::TextureViewDescriptor {
                        dimension: Some(g::TextureViewDimension::D2),
                        base_array_layer: *layer,
                        array_layer_count: Some(1),
                        ..Default::default()
                    })
                } else {
                    let t = make(output.color.unwrap(), g::TextureUsages::COPY_SRC);
                    let view = t.create_view(&Default::default());
                    scratch = Some(t);
                    view
                };
                (colour, depth, None)
            }
        };
        {
            let stamp = self.gpu.stamp(&p.name);
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("web scene"),
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view: &colour,
                    depth_slice: None,
                    resolve_target: resolve.as_ref(),
                    ops: g::Operations {
                        load: g::LoadOp::Clear(g::Color {
                            r: clear[0],
                            g: clear[1],
                            b: clear[2],
                            a: 1.,
                        }),
                        store: if resolve.is_some() {
                            g::StoreOp::Discard
                        } else {
                            g::StoreOp::Store
                        },
                    },
                })],
                depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(g::Operations {
                        load: g::LoadOp::Clear(1.),
                        store: g::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: stamp.as_ref().map(Stamp::writes),
                ..Default::default()
            });
            // 2×2 화소 묶음의 홀짝을 타깃과 맞춰야 dFdx가 웹과 같다.
            if let Some(([x, y, w, h], false, ..)) = &place {
                pass.set_viewport((x % 2) as f32, (y % 2) as f32, *w as f32, *h as f32, 0., 1.);
            }
            if let Some(id) = sky {
                self.background(&mut pass, p, id, output);
            }
            self.encode(&mut pass, &items);
        }
        if let (Some(scratch), Some(([x, y, w, h], _, texture, layer, ..))) = (&scratch, &place) {
            let mut to = texture.as_image_copy();
            to.origin = g::Origin3d {
                x: *x,
                y: *y,
                z: *layer,
            };
            let mut from = scratch.as_image_copy();
            from.origin = g::Origin3d {
                x: x % 2,
                y: y % 2,
                z: 0,
            };
            let size = g::Extent3d {
                width: *w,
                height: *h,
                depth_or_array_layers: 1,
            };
            encoder.copy_texture_to_texture(from, to, size);
        }
        // 다시 찍은 프로브는 걸러 둔 환경맵을 새로 만들어야 한다.
        if let Some((.., true, id)) = place {
            let stale: Vec<_> = self
                .probes
                .values()
                .filter(|p| p.target == Some(id) || p.kind == "blend")
                .map(|p| p.id)
                .collect();
            for id in stale {
                self.environments.remove(&id);
                self.binds.retain(|k, _| k.1 != 0);
            }
        }
        self.film = Some(film);
    }

    /// sRGB로 부호화된 최종 화면. 0행이 아래쪽이다.
    pub fn output(&self) -> Option<&g::Texture> {
        self.film.as_ref().map(|f| &f.output)
    }

    /// 최종 화면을 `view`에 바로 선 방향으로 옮긴다. `format`은 sRGB 형식이어야 한다.
    /// 뒤에 UI를 선형 공간에서 겹칠 수 있다.
    pub fn present(&mut self, encoder: &mut g::CommandEncoder, view: &g::TextureView, format: g::TextureFormat) {
        let device = &self.gpu.device;
        if self.blit.as_ref().is_none_or(|b| b.0 != format) {
            let module = device.create_shader_module(g::ShaderModuleDescriptor {
                label: Some("present"),
                source: g::ShaderSource::Wgsl(
                    "@group(0) @binding(0) var image: texture_2d<f32>;
                    @vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
                        return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
                    }
                    @fragment fn upright(@builtin(position) at: vec4f) -> @location(0) vec4f {
                        let p = vec2u(at.xy);
                        return vec4f(textureLoad(image, vec2u(p.x, textureDimensions(image).y - 1u - p.y), 0).rgb, 1.);
                    }"
                    .into(),
                ),
            });
            let pipeline = device.create_render_pipeline(&g::RenderPipelineDescriptor {
                label: Some("present"),
                layout: None,
                vertex: g::VertexState {
                    module: &module,
                    entry_point: Some("vertex"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(g::FragmentState {
                    module: &module,
                    entry_point: Some("upright"),
                    compilation_options: Default::default(),
                    targets: &[Some(format.into())],
                }),
                multiview_mask: None,
                cache: None,
            });
            self.blit = Some((format, pipeline));
        }
        let Some(film) = &self.film else {
            return;
        };
        let pipeline = &self.blit.as_ref().unwrap().1;
        let image = film.output.create_view(&g::TextureViewDescriptor {
            format: Some(g::TextureFormat::Rgba8UnormSrgb),
            usage: Some(g::TextureUsages::TEXTURE_BINDING),
            ..Default::default()
        });
        let group = device.create_bind_group(&g::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[g::BindGroupEntry {
                binding: 0,
                resource: g::BindingResource::TextureView(&image),
            }],
        });
        let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: Some("present"),
            color_attachments: &[Some(g::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: g::Operations {
                    load: g::LoadOp::Clear(g::Color::BLACK),
                    store: g::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }

    fn read(&self, texture: &g::Texture, texel: u32) -> Vec<u8> {
        let (w, h) = (texture.width(), texture.height());
        let stride = (w * texel).next_multiple_of(g::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.gpu.device.create_buffer(&g::BufferDescriptor {
            label: Some("capture"),
            size: (stride * h) as u64,
            usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            g::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: g::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
            },
            texture.size(),
        );
        self.gpu.queue.submit([encoder.finish()]);
        buffer.map_async(g::MapMode::Read, .., |r| r.expect("image readback"));
        self.wait();
        let data = buffer.slice(..).get_mapped_range().unwrap();
        data.chunks_exact(stride as usize)
            .rev()
            .flat_map(|row| row[..(w * texel) as usize].iter().copied())
            .collect()
    }

    /// 최종 화면(sRGB RGBA8)을 위에서 아래로 읽는다.
    pub fn pixels(&self) -> Vec<u8> {
        self.read(self.output().expect("먼저 그려야 합니다."), 4)
    }

    /// 후처리 전 본 화면(선형 RGBA)을 위에서 아래로 읽는다.
    pub fn linear(&self) -> Vec<f32> {
        let film = self.film.as_ref().expect("먼저 그려야 합니다.");
        let data = self.read(&film.linear_scene, 8);
        data.as_chunks().0.iter().map(|b| texture::from_half(u16::from_le_bytes(*b))).collect()
    }

    /// 렌더 타깃에 그리는 패스의 결과를 패스 순서대로 RGBA16F 바이트로 읽는다.
    pub fn target_images(&self) -> Vec<Vec<u8>> {
        let ids = self.passes.iter().filter_map(|p| p.target.as_ref());
        ids.filter_map(|t| self.targets.get(&t.id))
            .filter(|t| t.format == HDR && !t.cube)
            .map(|t| self.read(&t.texture, 8))
            .collect()
    }

    pub fn profile(&mut self, on: bool) {
        self.gpu.profiler = on.then(|| Profiler::new(&self.gpu.device, &self.gpu.queue)).flatten();
    }

    pub fn wait(&self) {
        self.gpu.device.poll(g::PollType::wait_indefinitely()).unwrap();
    }
}

/// 고친 깊이 재질이 화소를 버리는지. 버리지 않으면 깊이만 쓴다.
fn custom_discards(source: &Source, kind: &str) -> bool {
    kind == "MeshDepthMaterial" && source.fragment.contains("discard")
}
