//! 장면 패스. 정렬, 제외, 그림자, 유니폼 값을 three.js r187의 `WebGLRenderer`에 맞춘다.
use super::{
    blur::{self, Blur, Held},
    canvas::Canvases,
    environment::{Filtered, Filters, Sifting},
    between::Between,
    film::{self, Film, HDR, Spare},
    frame::{DAY, DUSK, FLOOR, Fold, HALL, Memory, SKIES, slant},
    gloss::{Floor, Lens},
    glsl::{Dimension, SHARP},
    gpu::{DEPTH, Feed, Gpu, Input, Map, Object, State, Values, floats, write},
    material::{Material, Side},
    motion::{Mover, Moves, Rail, first, nudged},
    native::{NATIVE, Native},
    planar::{self, Planar},
    profile::{Profiler, Stamp},
    program::{LIBRARY, Lights, Params, Source, hash, origin},
    rays::{self, Rays},
    scn::{self, Background, Bundle, Frustum, Kind, Light, Pass},
    shafts::{Beam, Shafts},
    temporal::Gather,
    texture::{self, Look, Mipper},
    upscale::Upscale,
    windscreen::Windscreen,
};
use glam::{DMat3, DMat4, DVec3, DVec4};
use seoul_port::{
    model::{NightParts, Part, SceneSink},
    scene::{windscreen::Drops, world::{cabin::Cabin, floor_plane::FloorPlane}},
};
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
/// 이미 그린 하늘에 다른 하늘을 더한다. 알파는 그대로 둔다.
pub(super) const ADDED: g::BlendState = g::BlendState {
    color: g::BlendComponent { src_factor: g::BlendFactor::One, dst_factor: g::BlendFactor::One, operation: g::BlendOperation::Add },
    alpha: g::BlendComponent { src_factor: g::BlendFactor::Zero, dst_factor: g::BlendFactor::One, operation: g::BlendOperation::Add },
};

/// 엮은 정점 버퍼의 배치.
pub(super) struct Layout {
    pub stride: u32,
    /// 이름, 형식, 자리(바이트).
    fields: &'static [(&'static str, g::VertexFormat, u32)],
}

pub(super) static COMMON: Layout = Layout {
    stride: WOVEN_STRIDE as u32 * 4,
    fields: &[
        ("position", floats(3), 0),
        ("normal", floats(3), 12),
        ("uv", floats(2), 24),
        ("color", floats(3), 32),
    ],
};

/// 이식한 장면의 `CoachVertex`(40바이트).
pub(super) static COACH: Layout = Layout {
    stride: 40,
    fields: &[
        ("position", floats(3), 0),
        ("uv", floats(2), 12),
        ("normal", g::VertexFormat::Snorm16x4, 20),
        ("color", g::VertexFormat::Unorm8x4, 28),
        ("railFinishBytes", g::VertexFormat::Uint8x4, 32),
        ("railSlide", g::VertexFormat::Snorm16x2, 36),
    ],
};

/// 인스턴스 하나: 행렬의 열 넷에서 위 세 행, 그다음 선형 색. 이식한 장면의 `Instance`와 같다.
pub(super) type Placed = [f32; 15];
pub(super) const PLACED: Placed = [1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0., 1., 1., 1.];

/// 고정 배치에 없는 정점 속성과 인스턴스별 속성.
pub(super) struct Stream {
    pub buffer: g::Buffer,
    pub components: u32,
    pub instanced: bool,
}

pub(super) struct MorphTable {
    view: g::TextureView,
    size: [u32; 2],
    pub count: u32,
    stride: u8,
    pub relative: bool,
}

pub(super) struct Geometry {
    /// 정점별 속성을 한 버퍼에 엮는다. 그리기마다 버퍼를 한 번만 건다.
    pub woven: g::Buffer,
    pub layout: &'static Layout,
    /// 버퍼 안에서 이 형상의 첫 정점. 이식한 모델은 여러 형상이 버퍼를 나눠 쓴다.
    pub base: u32,
    /// 원래 있던 속성의 이름과 성분 수.
    pub attributes: HashMap<String, u32>,
    pub streams: HashMap<String, Stream>,
    pub index: Option<Indices>,
    pub vertices: u32,
    pub range: (u32, Option<u32>),
    pub instances: Option<u32>,
    pub sphere: Option<[f64; 4]>,
    pub morph: Option<MorphTable>,
}

/// 형상이 쓰는 색인의 자리.
#[derive(Clone)]
pub(super) struct Indices {
    pub buffer: g::Buffer,
    pub format: g::IndexFormat,
    pub first: u32,
    pub count: u32,
}

pub(super) struct Instances {
    /// 웹 묶음은 성분의 구간만 보내므로 원본을 남긴다. 이식한 모델은 비어 있다.
    pub data: Vec<Placed>,
    pub buffer: g::Buffer,
    /// 버퍼 안에서 첫 인스턴스의 자리.
    pub first: u32,
    pub capacity: u32,
    /// 웹 물체에 `instanceColor`가 있는지. 없으면 색을 읽지 않는 셰이더를 쓴다.
    pub coloured: bool,
    pub morph: Option<g::TextureView>,
    /// 제자리에서 고쳐 쓰는 모프 가중치.
    pub weights: Option<g::Texture>,
    /// 뼈대로 움직이는 사람의 자세. 인스턴스마다 한 줄이다.
    pub poses: Option<(g::Texture, g::TextureView)>,
    /// 고친 셰이더만 읽는 인스턴스별 속성.
    pub streams: HashMap<String, Stream>,
    pub count: u32,
    pub sphere: Option<[f64; 4]>,
    /// [`CLUSTER`]개씩 묶은 인스턴스를 감싸는 구. 화면 밖의 묶음은 그리지 않는다. 배치가
    /// 바뀌는 인스턴스에는 없다.
    pub clusters: Vec<[f64; 4]>,
    /// 형상의 구간마다 다른 인스턴스를 그릴 때 화면과 그림자에 그릴 것.
    pub parts: Option<[Vec<Part>; 2]>,
}

/// 한 번에 제외를 판단하는 인스턴스의 수.
pub(super) const CLUSTER: usize = 8;

/// 이웃한 인스턴스를 묶는 구. 순서를 바꾸지 않으므로 그린 결과도 같다.
pub(super) fn clusters(instances: &[Placed], sphere: Option<[f64; 4]>) -> Vec<[f64; 4]> {
    let Some([x, y, z, r]) = sphere.filter(|_| instances.len() >= CLUSTER * 2) else {
        return vec![];
    };
    let ball = |m: &Placed| {
        let column = |c: usize| DVec3::new(m[c * 3] as f64, m[c * 3 + 1] as f64, m[c * 3 + 2] as f64);
        let (a, b, c) = (column(0), column(1), column(2));
        let scale = a.length_squared().max(b.length_squared()).max(c.length_squared()).sqrt();
        (a * x + b * y + c * z + column(3), r * scale)
    };
    instances
        .chunks(CLUSTER)
        .map(|part| {
            let (mut low, mut high) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
            for (centre, radius) in part.iter().map(ball) {
                low = low.min(centre - radius);
                high = high.max(centre + radius);
            }
            let centre = (low + high) / 2.;
            let reach = part.iter().map(ball).map(|(c, r)| c.distance(centre) + r).fold(0., f64::max);
            // 정점을 조금 움직이는 셰이더와 반올림의 여유.
            [centre.x, centre.y, centre.z, reach + 1.]
        })
        .collect()
}

pub(super) struct Texture {
    pub view: g::TextureView,
    pub sampler: g::Sampler,
    pub channel: u8,
    pub matrix: [f64; 9],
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
#[derive(Clone)]
struct Item {
    draw: u32,
    pipeline: usize,
    shader: usize,
    offsets: [u32; 3],
    /// 바인드 그룹을 다시 쓰기 위한 열쇠.
    keys: [u64; 3],
    geometry: u32,
    instances: Option<u32>,
    /// 그릴 것: 형상의 구간과 인스턴스의 구간.
    runs: Vec<[(u32, u32); 2]>,
}
impl Item {
    /// 형상의 구간을 갈라 모은 색인의 `from`부터 `to` 앞까지로 바꾼다.
    fn over(mut self, from: u32, to: u32) -> Self {
        self.runs.iter_mut().for_each(|run| run[0] = (from, to));
        self
    }
    /// `parts`에 드는 것만 남긴다. 화면 밖이라 빠진 묶음은 그대로 빠진다.
    fn within(mut self, parts: &[Part]) -> Option<Self> {
        self.runs = shared(&self.runs, parts);
        (!self.runs.is_empty()).then_some(self)
    }
}
/// 역의 안과, 눈의 높이를 따르는 것을 등의 몫이 같은 무리로 묶는다. `shades`는 `rising`마다의 몫이다.
/// 비치는 것은 색인의 차례를 지키고, 이어진 구간은 하나로 합쳐 그리기를 늘리지 않는다.
fn lots(night: &NightParts, shades: &[u8]) -> Vec<(u8, Vec<Part>)> {
    let rising = night.rising.iter().zip(shades).flat_map(|(r, shade)| r.parts.iter().map(move |p| (*shade, *p)));
    let mut all: Vec<(u8, Part)> = night.inside.iter().map(|p| (scn::SHADES, *p)).chain(rising).collect();
    if night.ordered {
        all.sort_by_key(|p| p.1.indices[0]);
    } else {
        all.sort_by_key(|p| std::cmp::Reverse(p.0));
    }
    let mut out: Vec<(u8, Vec<Part>)> = vec![];
    for (shade, part) in all {
        let Some((_, parts)) = out.last_mut().filter(|l| l.0 == shade) else {
            out.push((shade, vec![part]));
            continue;
        };
        match parts.last_mut() {
            Some(last) if last.instances == part.instances && last.indices[1] == part.indices[0] => last.indices[1] = part.indices[1],
            _ => parts.push(part),
        }
    }
    out
}
/// 눈의 높이. 보는 행렬은 돌리고 옮기기만 하므로 뒤집지 않고 셈한다.
fn eye_height(view: &DMat4) -> f64 {
    -view.y_axis.truncate().dot(view.w_axis.truncate())
}
/// 두 구간 목록이 함께 덮는 구간.
fn shared(runs: &[[(u32, u32); 2]], parts: &[Part]) -> Vec<[(u32, u32); 2]> {
    let both = |(a, b): (u32, u32), [c, d]: [u32; 2]| Some((a.max(c), b.min(d))).filter(|r| r.0 < r.1);
    runs.iter().flat_map(|[range, copies]| parts.iter().filter_map(|p| Some([both(*range, p.indices)?, both(*copies, p.instances)?]))).collect()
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
    frustum: Frustum,
    fog: bool,
    environment: Option<u32>,
    reach: Option<(u32, u32)>,
    output: Output,
    /// 재질의 그림을 또렷한 밉에서 읽는다. 늘릴 본 화면에서만 참이다.
    sharp: bool,
    blocks: Map<usize, u32>,
    /// 번호로 찾는 `values`. 처음 쓰는 이름만 문자열로 찾아 `numbers`에 옮긴다.
    table: Vec<Option<(usize, usize)>>,
    numbers: Vec<f64>,
}

impl Context {
    /// 같은 곳을 `open`의 빛으로 그린다. `reach`는 그 환경맵의 크기다.
    fn in_the_open(&self, open: &scn::Open, reach: (u32, u32)) -> Self {
        let mut values = self.values.clone();
        values.insert("envMapIntensity".into(), vec![open.intensity]);
        values.insert("envMapRotation".into(), rotation([0.; 3]));
        values.insert("web_envMapMaxLod".into(), vec![reach.0 as f64]);
        // 트인 곳은 하늘만 비추므로 구름의 몫이 다 든다.
        if let Some(cover) = self.values.get("web_overcastOpen") {
            values.insert("web_overcast".into(), cover.clone());
        }
        // 불빛은 위에서 더 많이 온다. 땅에서 돌아오는 몫은 추정이다.
        for (side, share) in [("skyColor", 1.), ("groundColor", 0.5)] {
            if let Some(v) = values.get_mut(&format!("hemisphereLights[0].{side}")) {
                v.iter_mut().zip(open.glow).for_each(|(v, g)| *v += share * g);
            }
        }
        Self { values, environment: Some(open.environment), reach: Some(reach), blocks: Map::default(), table: vec![], numbers: vec![], ..*self }
    }

    /// `share`만큼 불 켜진 역에 든 차의 겉이 받는 빛. 다 들면 위를 보는 면이 `self`에서와 같이 밝다.
    /// 차체의 셰이더는 하늘빛의 초록이 `DAWN`을 넘으면 낮으로 치므로, 그 넘는 몫과 역의 몫은 방향 없는 빛으로 준다.
    /// 비치는 그림은 둘을 섞을 수 없어, 역의 것이 절반까지 옅어져 사라진 뒤에 밤하늘의 것이 짙어진다.
    fn beside_the_lamps(&self, open: &scn::Open, reach: (u32, u32), share: f64) -> Self {
        let room = match open.glow[1] * (1. - share) {
            green if green > 0. => ((DAWN - self.sky_green()) / green).clamp(0., 1.),
            _ => 1.,
        };
        let sky = open.glow.map(|g| g * (1. - share) * room);
        let kept = if self.environment.is_some() && self.reach.is_some() { (2. * share - 1.).max(0.) } else { 0. };
        let mut made = self.in_the_open(&scn::Open { glow: sky, intensity: open.intensity * (1. - 2. * share).max(0.), ..*open }, reach);
        made.values.entry("web_overcast".into()).and_modify(|v| v[1] *= (1. - 2. * share).max(0.));
        if kept > 0. {
            (made.environment, made.reach) = (self.environment, self.reach);
            for name in ["envMapIntensity", "envMapRotation", "web_envMapMaxLod", "web_overcast"] {
                match self.values.get(name) {
                    Some(v) => made.values.insert(name.into(), v.clone()),
                    None => made.values.remove(name),
                };
            }
            made.values.entry("envMapIntensity".into()).and_modify(|v| v.iter_mut().for_each(|v| *v *= kept));
            made.values.entry("web_overcast".into()).and_modify(|v| v[1] *= kept);
        }
        let around = made.values.entry("ambientLightColor".into()).or_insert_with(|| vec![0.; 3]);
        for (k, v) in around.iter_mut().enumerate().take(3) {
            // 역의 그림이 남은 만큼은 그 그림이 밝힌다.
            *v += open.glow[k] * (1. - share) + open.lit[k] * (share - kept) - sky[k];
        }
        made
    }
    fn sky_green(&self) -> f64 {
        self.values.get("hemisphereLights[0].skyColor").map_or(0., |v| v[1])
    }

    fn block(&mut self, gpu: &Gpu, shader: usize) -> Vec<u8> {
        let shader = &gpu.shaders[shader];
        let mut out = vec![0; shader.program.blocks[0].size as usize];
        self.table.resize(gpu.names.len(), None);
        for (name, slot) in &shader.frame {
            let (from, to) = *self.table[*name as usize].get_or_insert_with(|| {
                let from = self.numbers.len();
                if let Some(v) = self.values.get(&gpu.names[*name as usize]) {
                    self.numbers.extend_from_slice(v);
                }
                (from, self.numbers.len())
            });
            write(&mut out, slot, &self.numbers[from..to]);
        }
        out
    }
}

/// 차체의 셰이더(rail-v3-body)가 낮으로 치기 시작하는 하늘빛은 0.48이다.
const DAWN: f64 = 0.47;

/// 지붕 없는 곳의 빛. 역에 걸친 차의 몫은 처음 쓸 때 만든다.
struct Outdoors {
    light: scn::Open,
    reach: (u32, u32),
    sky: Context,
    shades: Vec<(u8, Context)>,
}
impl Outdoors {
    fn new(c: &Context, light: scn::Open, reach: (u32, u32)) -> Self {
        Self { light, reach, sky: c.in_the_open(&light, reach), shades: vec![] }
    }
    fn shaded(&mut self, hall: &Context, shade: u8) -> &mut Context {
        if shade == 0 && self.sky.sky_green() <= DAWN {
            return &mut self.sky;
        }
        let at = self.shades.iter().position(|s| s.0 == shade).unwrap_or_else(|| {
            let share = f64::from(shade) / f64::from(scn::SHADES);
            self.shades.push((shade, hall.beside_the_lamps(&self.light, self.reach, share)));
            self.shades.len() - 1
        });
        &mut self.shades[at].1
    }
}

/// 이번 프레임에 고쳐 쓸 버퍼와 표의 조각. 조각마다 올리면 그때마다 Metal 버퍼가 하나씩 생기므로
/// 모아서 한 버퍼로 올리고 그리기 전에 옮긴다.
#[derive(Default)]
pub(super) struct Uploads {
    data: Vec<u8>,
    list: Vec<(usize, Upload)>,
}

/// 모아 둔 자료의 한 자리에서 옮길 곳.
enum Upload {
    Buffer { to: g::Buffer, at: u64, size: usize },
    /// 표의 첫 줄부터 `rows`개. 줄은 256바이트의 배수로 벌려 놓았다.
    Table { to: g::Texture, stride: u32, rows: u32 },
    Keep(Keep),
}

/// 고쳐 쓰기 전에 앞 장의 것을 남기는 일. 자료 없이 차례만 지킨다.
pub(super) enum Keep {
    Buffer { from: g::Buffer, at: u64, to: g::Buffer, spot: u64, size: u64 },
    Clear { to: g::Buffer, spot: u64, size: u64 },
    /// 표의 `row`번째 줄부터 `rows`개를 `spot`번째 줄로 옮긴다.
    Rows { from: g::Texture, row: u32, to: g::Texture, spot: u32, rows: u32 },
}

impl Uploads {
    pub fn push(&mut self, buffer: &g::Buffer, at: u64, data: &[u8]) {
        if !data.is_empty() {
            self.list.push((self.data.len(), Upload::Buffer { to: buffer.clone(), at, size: data.len() }));
            self.data.extend_from_slice(data);
        }
    }

    /// `texelFetch`로 읽는 표를 첫 줄부터 고쳐 쓴다. 표보다 긴 자료는 버린다.
    pub fn push_table(&mut self, table: &g::Texture, data: &[u8]) {
        let texel = table.format().block_copy_size(None).unwrap() as usize;
        let row = table.width() as usize * texel;
        let rows = (data.len() / row).min(table.height() as usize);
        if rows == 0 {
            return;
        }
        // 옮기는 명령은 화소의 배수에서 시작해야 한다.
        self.data.resize(self.data.len().next_multiple_of(texel), 0);
        let stride = row.next_multiple_of(g::COPY_BYTES_PER_ROW_ALIGNMENT as usize);
        self.list.push((self.data.len(), Upload::Table { to: table.clone(), stride: stride as u32, rows: rows as u32 }));
        for line in data.chunks_exact(row).take(rows) {
            self.data.extend_from_slice(line);
            self.data.resize(self.data.len() + stride - row, 0);
        }
    }

    /// 뒤에 넣는 자료보다 먼저 옮긴다.
    pub fn keep(&mut self, step: Keep) {
        self.list.push((self.data.len(), Upload::Keep(step)));
    }

    /// 그리지 않는 동안 많이 쌓였는지.
    pub fn is_heavy(&self) -> bool {
        self.data.len() > 4 << 20
    }

    /// 넣은 순서대로 옮기는 명령.
    pub fn flush(&mut self, device: &g::Device) -> Option<g::CommandBuffer> {
        if self.list.is_empty() {
            return None;
        }
        let staging = device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("uploads"),
            contents: &self.data,
            usage: g::BufferUsages::COPY_SRC,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        for (from, part) in self.list.drain(..) {
            match part {
                Upload::Buffer { to, at, size } => encoder.copy_buffer_to_buffer(&staging, from as u64, &to, at, size as u64),
                Upload::Table { to, stride, rows } => {
                    let layout = g::TexelCopyBufferLayout {
                        offset: from as u64,
                        bytes_per_row: Some(stride),
                        rows_per_image: None,
                    };
                    let size = g::Extent3d {
                        width: to.width(),
                        height: rows,
                        depth_or_array_layers: 1,
                    };
                    encoder.copy_buffer_to_texture(g::TexelCopyBufferInfo { buffer: &staging, layout }, to.as_image_copy(), size);
                }
                Upload::Keep(Keep::Buffer { from, at, to, spot, size }) => encoder.copy_buffer_to_buffer(&from, at, &to, spot, size),
                Upload::Keep(Keep::Clear { to, spot, size }) => encoder.clear_buffer(&to, spot, Some(size)),
                Upload::Keep(Keep::Rows { from, row, to, spot, rows }) => {
                    let (mut source, mut place) = (from.as_image_copy(), to.as_image_copy());
                    (source.origin.y, place.origin.y) = (row, spot);
                    let size = g::Extent3d { width: to.width(), height: rows, depth_or_array_layers: 1 };
                    encoder.copy_texture_to_texture(source, place, size);
                }
            }
        }
        self.data.clear();
        Some(encoder.finish())
    }
}

#[derive(Default)]
struct Arena {
    data: Vec<u8>,
}

impl Arena {
    const LIMIT: u64 = 32 << 20;
    /// 0으로 채운 자리를 잡고 시작 위치를 준다.
    fn reserve(&mut self, size: usize) -> (u32, &mut [u8]) {
        let at = self.data.len();
        self.data.resize((at + size).next_multiple_of(256), 0);
        (at as u32, &mut self.data[at..at + size])
    }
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
    side: Side,
    mirrored: bool,
}

pub struct Stats {
    pub draws: usize,
    pub triangles: u64,
    /// 바닥에 비친 장면의 그리기. `draws`에는 넣지 않는다.
    pub mirrored: usize,
    pub skipped: BTreeMap<String, usize>,
    /// 셰이더가 아직 준비되지 않아 이번에 미룬 그리기. [`Renderer::patient`]를 끌 때만 생긴다.
    pub waiting: usize,
    /// 다른 스레드가 그리는 화면을 기다린 ms와, 다 받지 못해 다음 프레임으로 넘겼는지.
    pub awaited: f64,
    pub behind: bool,
}

pub struct Renderer {
    pub gpu: Gpu,
    pub(super) public: PathBuf,
    pub(super) mipper: Mipper,
    filters: Filters,
    pub(super) geometry: Map<u32, Geometry>,
    pub(super) instances: Map<u32, Instances>,
    images: Map<u32, scn::Image>,
    pub(super) pixels: HashMap<u32, texture::Pixels>,
    /// 화소 없이 명령만 온 캔버스가 있다.
    replays: bool,
    samplers: Map<u32, scn::Texture>,
    pub(super) textures: Map<u32, Texture>,
    targets: Map<u32, Target>,
    probes: Map<u32, scn::Probe>,
    environments: Map<u32, Filtered>,
    skies: Map<u32, g::TextureView>,
    pub(super) programs: Map<u32, (u64, Source)>,
    pub(super) materials: Map<u32, Material>,
    /// 프로그램의 자리에 맞춰 쓴 재질 값.
    blocks: Map<u32, Vec<(usize, Vec<u8>)>>,
    pub(super) draws: Map<u32, Arc<scn::Draw>>,
    pub(super) passes: Vec<Pass>,
    /// 지금 패스 목록을 이미 그렸다. 렌더 타깃은 새 묶음이 올 때까지 다시 그리지 않는다.
    drawn: bool,
    lists: HashMap<(String, u32, Option<[u32; 4]>), Vec<u32>>,
    pub(super) frame: scn::Frame,
    prepared: Map<Slot, Option<Prepared>>,
    classes: Vec<(Output, Lights, bool, bool)>,
    binds: Map<(usize, u8, u64), g::BindGroup>,
    uniform: g::Buffer,
    pub(super) uploads: Uploads,
    shadows: HashMap<u32, (g::Texture, g::TextureView)>,
    blank: Blank,
    pub(super) film: Option<Film>,
    /// 전등과 해처럼 빛나는 것이 화면의 흰색보다 몇 배까지 밝은지. 없으면 흰색까지만 그린다.
    pub peak: Option<f64>,
    /// 화면보다 작게 그린 그림을 MetalFX로 늘린다. `upscale::supported`일 때만 켠다.
    pub upscale: Upscale,
    /// 시간 방식으로 한 변을 늘릴 수 있는 배율, `upscale::reach`의 값. 없으면 시간 방식 대신 공간 방식으로 늘린다.
    pub reach: Option<f64>,
    /// 앞 장과의 가운데 장을 MetalFX로 만든다. `between::lack`이 없을 때만 켠다. 만들지 못하면 꺼진다.
    pub interpolate: bool,
    /// 이번 장의 시각(초). 앞 장과의 간격을 잰다.
    pub clock: f64,
    /// 보간을 켠 동안만 있다. 움직임 벡터도 이때 함께 만든다.
    between: Option<Between>,
    /// 살갗의 빛 번짐을 색마다 달리한다. 화질 낮음에서는 듣지 않는다.
    pub skin: bool,
    /// 거울로 삼을 바닥. 있으면 장면을 뒤집어 작게 한 번 더 그린다. 화질 낮음에서는 듣지 않는다.
    pub floor: Option<FloorPlane>,
    pub(super) planar: Option<Planar>,
    /// 전조등의 빛줄기를 그린다. 화질 낮음에서는 듣지 않는다.
    pub shafts: bool,
    /// 비나 눈이 올 때 시점이 바깥에 있는 몫. 마른 날과 굴속에서는 0이다. 빛줄기가 읽는다.
    pub(super) wet: f64,
    /// 반사에 비치는 구름(`frame.rs`의 `overcast`). 맑으면 모두 0이다.
    pub(super) overcast: [f64; 8],
    /// 빛줄기를 켠 동안만 있다.
    air: Option<Shafts>,
    /// 움직임 흐림. 화질 낮음에서는 듣지 않는다.
    pub blur: bool,
    /// 흐림을 켠 동안만 있다. 움직임 벡터도 이때 함께 만든다.
    smear: Option<Blur>,
    /// 눈이 타고 있는 차. 그 안은 흐리지 않는다.
    pub cabin: Option<Cabin>,
    /// 화소마다 앞 장의 자리로 가는 움직임을 남긴다.
    pub motion: bool,
    /// 장면 대신 그 움직임을 색으로 보인다. [`Self::motion`]과 함께 켜는 개발용이다.
    pub motion_shown: bool,
    pub(super) moves: Option<Moves>,
    /// 구석의 그늘에 하드웨어 광선을 더한다. `rays::supported`일 때만 듣는다.
    pub rays: bool,
    /// 광선에 쓰는 모든 것. 끈 동안에는 없다.
    pub(super) tracer: Option<Box<Rays>>,
    /// 메모리가 모자라 광선을 그만두었다.
    pub(super) starved: bool,
    samples: u32,
    pub(super) grade: super::grade::Grade,
    drawing: [u32; 2],
    /// 처음 보는 셰이더를 기다렸다가 그린다.
    patient: bool,
    /// 셰이더를 미리 만들기 시작한 화질. 높음, 낮음 순서다.
    warmed: [bool; 2],
    /// 첫 필름이 물려받을 것을 만드는 스레드.
    early: Option<std::thread::JoinHandle<Spare>>,
    /// [`Self::live`]을 불렀다.
    streaming: bool,
    /// 지난 프레임에 미룬 그리기가 있었다.
    late: bool,
    /// 빠진 물체가 있는 채로 찍은 프로브. 셰이더가 준비되면 한 번 다시 찍는다.
    retry: Vec<Pass>,
    /// 장면에서 없어졌지만 `retry`가 아직 쓰는 렌더 타깃.
    spent: Vec<u32>,
    /// 묶음이 쓰는 사진 가운데 다른 스레드가 풀고 있는 것의 경로와 이미지 번호.
    pub(super) wanted: HashMap<String, HashSet<u32>>,
    /// 묶음을 이어 그릴 때 미리 풀고 걸러 둔 파노라마. 하늘이 처음 보이는 갱구에서 멈추지 않게 한다.
    pub(super) panoramas: HashMap<String, (texture::Pixels, Option<Filtered>)>,
    waiting: usize,
    failures: BTreeMap<String, usize>,
    removed: scn::Removed,
    canvases: Canvases,
    blit: Option<(g::TextureFormat, g::RenderPipeline)>,
    pub(super) native: Native,
    pub(super) memory: Memory,
    /// 거르는 중인 역 환경맵.
    sifting: Option<Sifting>,
    /// 본 화면에 광택 있는 재질이 보인다.
    shiny: bool,
    /// 이번 프레임의 앞유리 방울과 그것을 그리는 단계. 처음 젖을 때 만든다.
    pub(super) drops: Option<Arc<Drops>>,
    windscreen: Option<Windscreen>,
    /// 시간 방식에서 이번 장을 늘린 뒤에 그릴 비와 눈, 창의 물방울.
    over: Vec<Item>,
}

/// three.js `Vector3.transformDirection`.
/// 모프나 자세의 표를 읽는 바인드 그룹의 열쇠. 인스턴스가 없으면 그 번호는 0이다.
fn posed(instances: Option<u32>, geometry: u32) -> u64 {
    (instances.unwrap_or(0) as u64) << 32 | (geometry as u64 + 1)
}
fn pose_of(key: u64) -> (u32, u32) {
    ((key >> 32) as u32, (key as u32).wrapping_sub(1))
}

fn direction(view: &DMat4, v: DVec3) -> Vec<f64> {
    view.transform_vector3(v).normalize_or_zero().to_array().to_vec()
}

/// `Matrix4.makeRotationFromEuler`(XYZ)의 전치.
fn rotation(e: [f64; 3]) -> Vec<f64> {
    let m = DMat3::from_rotation_x(e[0]) * DMat3::from_rotation_y(e[1]) * DMat3::from_rotation_z(e[2]);
    m.transpose().to_cols_array().to_vec()
}

pub(super) struct ShadowView {
    pub(super) view: DMat4,
    pub(super) projection: DMat4,
}

pub(super) fn shadow_view(light: &Light, shadow: &scn::Shadow) -> ShadowView {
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
            if let (false, Some(left), Some(right)) = (spot, s.camera.left, s.camera.right) {
                // 깊이 1만큼 떨어진 물체의 가장자리가 지도에서 번지는 반지름.
                set(group, i, "shadowSpread", vec![s.disc * (s.camera.far - s.camera.near) / (right - left)]);
                // 비교하는 깊이가 따라가는 기울기의 끝. 빛이 낮으면 평평한 땅부터 이보다 비스듬하다.
                set(group, i, "shadowSteep", vec![(1.25 * s.disc.abs() * slant(l)).max(0.0116)]);
            }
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
        let rays = rays::features(adapter);
        g::DeviceDescriptor {
            label: Some("web scene"),
            required_features: adapter.features() & (g::Features::FLOAT32_FILTERABLE | g::Features::SHADER_BARYCENTRICS | g::Features::TIMESTAMP_QUERY | g::Features::TEXTURE_COMPRESSION_ASTC) | rays,
            required_limits: adapter.limits(),
            // SAFETY: 시험 중인 기능 가운데 광선만 쓴다. 가속 구조는 GPU가 다 만든 뒤에만 읽고, 형상은 모두 앱에 든 것이다.
            experimental_features: if rays.is_empty() { Default::default() } else { unsafe { g::ExperimentalFeatures::enabled() } },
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
        let (mut mipper, mut filters) = (Mipper::new(&device), Filters::new(&device));
        let gpu = Gpu::new(device, queue);
        mipper.gate = gpu.gate.clone();
        mipper.packer = super::astc::Packer::new(&gpu.device);
        filters.mipper.gate = gpu.gate.clone();
        Self {
            mipper,
            filters,
            gpu,
            public,
            geometry: Map::default(),
            instances: Map::default(),
            images: Map::default(),
            pixels: HashMap::new(),
            replays: false,
            samplers: Map::default(),
            textures: Map::default(),
            targets: Map::default(),
            probes: Map::default(),
            environments: Map::default(),
            skies: Map::default(),
            programs: Map::default(),
            materials: Map::default(),
            blocks: Map::default(),
            draws: Map::default(),
            passes: vec![],
            drawn: false,
            lists: HashMap::new(),
            frame: Default::default(),
            prepared: Map::default(),
            classes: vec![],
            binds: Map::default(),
            uniform,
            uploads: Uploads::default(),
            shadows: HashMap::new(),
            blank,
            film: None,
            peak: None,
            upscale: Upscale::Off,
            reach: None,
            interpolate: false,
            clock: 0.,
            between: None,
            skin: false,
            floor: None,
            planar: None,
            shafts: false,
            wet: 0.,
            overcast: [0.; 8],
            air: None,
            blur: false,
            smear: None,
            cabin: None,
            motion: false,
            motion_shown: false,
            moves: None,
            rays: false,
            tracer: None,
            starved: false,
            samples: 4,
            grade: Default::default(),
            drawing: [0; 2],
            patient: true,
            warmed: [false; 2],
            early: None,
            streaming: false,
            late: false,
            retry: vec![],
            spent: vec![],
            wanted: HashMap::new(),
            panoramas: HashMap::new(),
            waiting: 0,
            failures: BTreeMap::new(),
            removed: Default::default(),
            canvases: Canvases::default(),
            blit: None,
            native: Native::default(),
            memory: Memory::default(),
            sifting: None,
            shiny: false,
            drops: None,
            windscreen: None,
            over: vec![],
        }
    }

    pub(super) fn vertex_buffer(&self, data: &[f32]) -> g::Buffer {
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
                Ok::<_, String>(Indices { buffer, format: g::IndexFormat::Uint32, first: 0, count: data.len() as u32 })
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
            layout: &COMMON,
            base: 0,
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
        let mut layers = vec![vec![0f32; (vertices * stride * 4) as usize]; targets as usize];
        for (k, name) in ["position", "normal", "color"].iter().enumerate() {
            for (layer, a) in layers.iter_mut().zip(m.attributes.get(*name).into_iter().flatten()) {
                for (v, p) in a.floats(blob)?.chunks_exact(a.size).enumerate() {
                    let at = (v * stride as usize + k) * 4;
                    for (c, value) in p.iter().take(4).enumerate() {
                        layer[at + c] = *value;
                    }
                    if k == 2 && a.size < 4 {
                        layer[at + 3] = 1.;
                    }
                }
            }
        }
        Ok(Some(self.morph_table(&layers, vertices, stride, m.relative)))
    }

    /// 대상마다 정점 순서로 늘어놓은 텍셀을 텍스처 배열로 올린다.
    pub(super) fn morph_table(&self, layers: &[Vec<f32>], vertices: u32, stride: u32, relative: bool) -> MorphTable {
        let most = self.gpu.device.limits().max_texture_dimension_2d;
        let texels = vertices * stride;
        let size = [texels.min(most), texels.div_ceil(most)];
        let layer = (size[0] * size[1] * 4) as usize;
        let mut data = vec![0f32; layer * layers.len()];
        for (to, from) in data.chunks_exact_mut(layer).zip(layers) {
            to[..from.len()].copy_from_slice(from);
        }
        let count = layers.len() as u32;
        let table = texture::table(
            &self.gpu.device,
            &self.gpu.queue,
            [size[0], size[1], count],
            g::TextureFormat::Rgba32Float,
            &data,
        );
        MorphTable {
            view: table.create_view(&g::TextureViewDescriptor {
                dimension: Some(g::TextureViewDimension::D2Array),
                ..Default::default()
            }),
            size,
            count,
            stride: stride as u8,
            relative,
        }
    }

    /// 버퍼를 새로 만들어 있던 것을 바꿨으면 참이다.
    fn load_instances(&mut self, record: &scn::Instances, blob: &[u8]) -> Result<bool, String> {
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
            return Ok(false);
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
            first: 0,
            capacity: capacity as u32,
            coloured: colour.is_some(),
            morph,
            weights: None,
            poses: None,
            streams: HashMap::new(),
            count: record.count,
            sphere: record.sphere,
            clusters: vec![],
            parts: None,
        };
        Ok(self.instances.insert(record.id, instances).is_some())
    }

    /// 사진을 다른 스레드에서 풀게 한다. 다 풀면 [`Self::receive_photos`]가 올린다.
    fn want(&mut self, path: &str, image: u32) {
        self.photos().request(path);
        self.wanted.entry(path.into()).or_default().insert(image);
    }

    pub(super) fn keep_panorama(&mut self, path: &str, pixels: &texture::Pixels) {
        if self.streaming {
            self.panoramas.insert(path.into(), (pixels.clone(), None));
        }
    }

    /// 뒤에서 푼 사진을 그 사진을 쓰는 웹 텍스처에 올린다.
    pub(super) fn photo_arrived(&mut self, path: &str, pixels: &texture::Pixels) -> Result<(), String> {
        let Some(images) = self.wanted.remove(path) else {
            return Ok(());
        };
        for id in images.iter().filter(|id| self.images.contains_key(id)) {
            self.pixels.insert(*id, pixels.clone());
        }
        let users = self.samplers.values().filter(|t| t.image.is_some_and(|i| images.contains(&i)));
        let users: Vec<_> = users.cloned().collect();
        for t in &users {
            self.load_texture(t)?;
            self.skies.remove(&t.id);
        }
        self.rebind(&users.iter().map(|t| t.id).collect::<Vec<_>>());
        if !self.replays {
            images.iter().for_each(|id| drop(self.pixels.remove(id)));
        }
        Ok(())
    }

    fn load_texture(&mut self, record: &scn::Texture) -> Result<(), String> {
        // 올린 뒤 화소를 놓은 사진을 다른 텍스처가 또 쓰면 파일에서 다시 푼다.
        if let Some(i) = record.image.and_then(|id| self.images.get(&id))
            && let Some(path) = i.path.clone()
            && !self.pixels.contains_key(&i.id)
        {
            let id = i.id;
            if self.streaming && !self.patient {
                self.want(&path, id);
            } else if let Some(p) = texture::decode(i, &[], &self.public)? {
                self.pixels.insert(id, p);
            }
        }
        let look = Look::from(record);
        let image = record.image.and_then(|id| self.images.get(&id).map(|i| (id, i)));
        let view = match image {
            Some((_, i)) if i.target.is_some() => self
                .targets
                .get(&i.target.unwrap())
                .map(|t| t.texture.create_view(&Default::default()))
                .ok_or("렌더 타깃 텍스처")?,
            Some((id, _)) if self.pixels.contains_key(&id) => {
                let p = &self.pixels[&id];
                let size = (p.width, p.height, p.half);
                texture::upload(&self.gpu.device, &self.gpu.queue, &mut self.mipper, size, &p.data, &look)
                    .create_view(&Default::default())
            }
            _ => self.blank.flat.clone(),
        };
        self.textures.insert(
            record.id,
            Texture {
                view,
                sampler: texture::sampler(&self.gpu.device, &look),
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
        // 다시 찍을 프로브의 타깃은 찍고 나서 지운다.
        self.spent.extend(&r.target);
        let held: HashSet<u32> = self.retry.iter().filter_map(|p| Some(p.target.as_ref()?.id)).collect();
        for id in std::mem::take(&mut self.spent) {
            if held.contains(&id) {
                self.spent.push(id);
            } else {
                self.targets.remove(&id);
            }
        }
        r.probe.iter().for_each(|i| {
            self.probes.remove(i);
            self.environments.remove(i);
        });
        self.drop_materials(&r.material);
        self.forget_draws(&r.draw);
        // 남은 바인드 그룹이 없어진 자료를 붙들지 않게 한다.
        if !r.probe.is_empty() {
            self.binds.retain(|k, _| k.1 != 0);
        }
        if !(r.geometry.is_empty() && r.instances.is_empty()) {
            self.binds.retain(|k, _| k.1 != 2);
        }
    }

    /// 없어졌거나 다시 온 그리기의 준비 결과를 버린다.
    pub(super) fn forget_draws(&mut self, ids: &[u32]) {
        if ids.is_empty() {
            return;
        }
        let gone: HashSet<u32> = ids.iter().copied().collect();
        self.prepared.retain(|k, _| !gone.contains(&k.draw));
        gone.iter().for_each(|i| drop(self.draws.remove(i)));
    }

    /// 모프나 자세의 표를 읽던 바인드 그룹을 지운다. 남겨 두면 없어진 표를 붙들고, 번호는 다시 쓰이지 않는다.
    pub(super) fn forget_poses(&mut self, instances: &[u32], geometry: &[u32]) {
        if instances.is_empty() && geometry.is_empty() {
            return;
        }
        let [instances, geometry]: [HashSet<u32>; 2] = [instances, geometry].map(|ids| ids.iter().copied().collect());
        self.binds.retain(|k, _| {
            let (i, g) = pose_of(k.2);
            k.1 != 2 || k.2 == 0 || !(instances.contains(&i) || geometry.contains(&g))
        });
    }

    /// 재질을 넣거나 바꾼다. 값만 바뀌었으면 유니폼만 다시 쓴다.
    pub(super) fn set_material(&mut self, id: u32, m: Material) {
        let old = self.materials.insert(id, m);
        self.blocks.remove(&id);
        if old.is_some_and(|o| o.structure != self.materials[&id].structure) {
            self.forget_materials(&[id]);
        }
    }

    pub(super) fn set_values(&mut self, id: u32, values: Values) {
        if let Some(m) = self.materials.get_mut(&id) {
            if let Some(moves) = &mut self.moves
                && let Some(rail) = Rail::of(&m.values)
            {
                moves.slid.entry(id).or_insert(rail);
            }
            m.values = values;
            self.blocks.remove(&id);
        }
    }

    pub(super) fn drop_materials(&mut self, ids: &[u32]) {
        for id in ids {
            self.materials.remove(id);
        }
        self.forget_materials(ids);
    }

    /// 바뀐 텍스처를 쓰는 재질의 준비 결과를 버린다.
    pub(super) fn rebind(&mut self, textures: &[u32]) {
        let stale: HashSet<u32> = textures.iter().copied().collect();
        let users = self.materials.iter().filter(|(_, m)| m.maps.values().chain(m.textures.values()).any(|t| stale.contains(t)));
        let users: Vec<u32> = users.map(|(id, _)| *id).collect();
        self.forget_materials(&users);
    }

    fn forget_materials(&mut self, ids: &[u32]) {
        if ids.is_empty() {
            return;
        }
        for id in ids {
            self.blocks.remove(id);
        }
        let gone: HashSet<u32> = ids.iter().copied().collect();
        self.prepared.retain(|k, _| !gone.contains(&k.material));
        self.binds.retain(|k, _| k.1 != 1 || !gone.contains(&(k.2 as u32)));
    }

    /// 이식한 재질이 이름으로 가리키는 렌더 타깃의 화면.
    pub(super) fn target_named(&mut self, name: &str) -> Option<g::TextureView> {
        let id = self.native_target(name)?;
        Some(self.targets.get(&id)?.texture.create_view(&Default::default()))
    }

    pub(super) fn has_target(&self, id: u32) -> bool {
        self.targets.contains_key(&id)
    }

    pub(super) fn target_size(&self, id: u32) -> Option<[u32; 2]> {
        self.targets.get(&id).map(|t| t.size)
    }

    /// 이름 있는 8비트 렌더 타깃을 만들고 그것을 읽는 텍스처의 화면을 바꾼다.
    pub(super) fn make_target(&mut self, id: u32, name: &str, size: [u32; 2]) {
        self.load_target(&scn::Target {
            id,
            kind: "flat".into(),
            width: size[0],
            height: size[1],
            scalar: "u8".into(),
            samples: 0,
        });
        self.show_target(id, name);
    }

    /// 이름 없이 필름과 같은 형식의 평면 렌더 타깃을 만든다.
    pub(super) fn make_plain(&mut self, id: u32, size: [u32; 2]) {
        self.load_target(&scn::Target {
            id,
            kind: "flat".into(),
            width: size[0],
            height: size[1],
            scalar: "f16".into(),
            samples: 0,
        });
    }

    pub(super) fn drop_target(&mut self, id: u32) {
        self.targets.remove(&id);
    }

    pub(super) fn make_cube(&mut self, id: u32, size: u32) {
        self.load_target(&scn::Target {
            id,
            kind: "cube".into(),
            width: size,
            height: size,
            scalar: "f16".into(),
            samples: 0,
        });
    }

    pub(super) fn target_view(&self, id: u32) -> g::TextureView {
        self.targets[&id].texture.create_view(&Default::default())
    }

    /// 프로브를 넣거나 바꾼다. 걸러 둔 환경맵은 다시 만든다.
    pub(super) fn set_probe(&mut self, p: scn::Probe) {
        self.environments.remove(&p.id);
        self.binds.retain(|k, _| k.1 != 0 || k.2 != p.id as u64 + 1);
        self.probes.insert(p.id, p);
    }

    /// 다 쓴 환경맵을 놓는다.
    pub(super) fn drop_probe(&mut self, id: u32) {
        self.environments.remove(&id);
        self.binds.retain(|k, _| k.1 != 0 || k.2 != id as u64 + 1);
        self.probes.remove(&id);
    }

    /// 푼 파노라마를 배경 텍스처와 환경맵의 원본으로 둔다.
    pub(super) fn set_panorama(&mut self, id: u32, pixels: &texture::Pixels) {
        let record = scn::Texture {
            id,
            image: Some(id),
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
        let size = (pixels.width, pixels.height, pixels.half);
        let made = texture::upload(&self.gpu.device, &self.gpu.queue, &mut self.mipper, size, &pixels.data, &Look::PANORAMA);
        let shown = Texture {
            view: made.create_view(&Default::default()),
            sampler: texture::sampler(&self.gpu.device, &Look::PANORAMA),
            channel: 0,
            matrix: record.matrix,
        };
        self.textures.insert(id, shown);
        self.samplers.insert(id, record);
        self.pixels.insert(id, pixels.clone());
        self.skies.remove(&id);
        self.environments.remove(&id);
        self.binds.retain(|k, _| k.1 != 0);
    }

    /// 이식한 장면이 만든 패스를 다음 [`Self::render`]에서 그린다.
    pub(super) fn set_passes(&mut self, passes: Vec<Pass>, frame: scn::Frame) {
        self.failures.clear();
        self.passes = passes;
        self.frame = frame;
        self.drawn = false;
    }

    pub(super) fn blank_view(&self) -> g::TextureView {
        self.blank.flat.clone()
    }

    /// 묶음을 적용한다. 첫 묶음이면 이전 장면을 비운다.
    pub fn apply(&mut self, data: &[u8]) -> Result<(), String> {
        let (b, blob) = Bundle::read(data)?;
        self.failures.clear();
        self.sweep();
        if b.full {
            self.retry.clear();
            self.spent.clear();
            self.wanted.clear();
            if self.streaming {
                self.patient(true);
            }
            // 이식한 모델은 따로 넣고 빼므로 남긴다.
            self.geometry.retain(|i, _| *i >= NATIVE);
            self.instances.retain(|i, _| *i >= NATIVE);
            self.images.retain(|i, _| *i >= NATIVE);
            self.pixels.retain(|i, _| *i >= NATIVE);
            self.canvases.clear();
            self.samplers.retain(|i, _| *i >= NATIVE);
            self.textures.retain(|i, _| *i >= NATIVE);
            self.targets.retain(|i, _| *i >= NATIVE);
            self.probes.retain(|i, _| *i >= NATIVE);
            self.environments.retain(|i, _| *i >= NATIVE);
            self.skies.retain(|i, _| *i >= NATIVE);
            self.programs.retain(|i, _| *i >= NATIVE);
            self.materials.retain(|i, _| *i >= NATIVE);
            self.blocks.clear();
            self.draws.retain(|i, _| *i >= NATIVE);
            self.lists.clear();
            self.shadows.clear();
            self.prepared.clear();
            self.binds.clear();
        }
        // 지난 준비 결과 가운데 새 레코드와 닿는 것만 버린다.
        let mut replaced = false;
        for r in &b.geometry {
            let geometry = self
                .load_geometry(r, blob)
                .map_err(|e| format!("형상 {}: {e}", r.id))?;
            replaced |= self.geometry.insert(r.id, geometry).is_some();
        }
        for r in &b.instances {
            replaced |= self
                .load_instances(r, blob)
                .map_err(|e| format!("인스턴스 {}: {e}", r.id))?;
        }
        if replaced {
            self.prepared.clear();
            self.binds.retain(|k, _| k.1 != 2);
        }
        if !b.target.is_empty() {
            self.binds.clear();
        }
        if !(b.geometry.is_empty() && b.instances.is_empty() && b.material.is_empty() && b.program.is_empty()) {
            // 빠진 자료가 이제 왔을 수 있다.
            self.prepared.retain(|_, p| p.is_some());
        }
        for t in &b.target {
            self.load_target(t);
        }
        // 사진 해독이 준비 시간의 대부분이라 나눠서 푼다. 달리는 중에는 그동안 멈추지 않게
        // 뒤에서 푼다. 캔버스가 사진을 그릴 수 있으면 먼저 부탁한 것까지 기다린다.
        let drawing = b.image.iter().any(|i| i.kind == "canvas" && i.pixels.is_none());
        if drawing && !self.wanted.is_empty() {
            self.receive_photos(true);
        }
        let behind = self.streaming && !b.full && !drawing;
        for i in b.image.iter().filter(|_| behind) {
            if let Some(path) = &i.path {
                if let Some((pixels, _)) = self.panoramas.get(path) {
                    self.pixels.insert(i.id, pixels.clone());
                    continue;
                }
                self.pixels.remove(&i.id);
                self.want(path, i.id);
            }
        }
        let now: Vec<&scn::Image> = b.image.iter().filter(|i| !(behind && i.path.is_some())).collect();
        let public = &self.public;
        let decoded: Vec<_> = std::thread::scope(|s| {
            let parts = now.len().div_ceil(8).max(1);
            let workers: Vec<_> = now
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
        if !stale.is_empty() {
            // 텍스처의 뷰, UV 채널, 변환 행렬이 재질에 묶여 있다.
            self.rebind(&stale.iter().map(|t| t.id).collect::<Vec<_>>());
        }
        // 사진은 파일에서 다시 풀 수 있으므로 GPU에 올린 뒤 화소를 놓는다.
        // 명령만 온 캔버스가 있으면 나중에도 사진을 그릴 수 있어 그대로 둔다.
        if !self.replays {
            let images = &self.images;
            self.pixels
                .retain(|id, p| *id >= NATIVE || p.half || images.get(id).is_none_or(|i| i.path.is_none()));
        }
        if !b.probe.is_empty() {
            self.binds.retain(|k, _| k.1 != 0);
        }
        for p in b.probe {
            self.environments.remove(&p.id);
            self.probes.insert(p.id, p);
        }
        self.native.arrived |= !b.program.is_empty();
        for p in b.program {
            let origin = hash(&[&p.vertex, &p.fragment]);
            let source = Source {
                vertex: p.vertex.into(),
                fragment: p.fragment.into(),
                defines: Default::default(),
            };
            self.programs.insert(p.id, (origin, source));
        }
        for m in b.material {
            self.set_material(m.id, m.into());
        }
        let again: Vec<u32> = b.draw.iter().map(|d| d.id).filter(|i| self.draws.contains_key(i)).collect();
        self.forget_draws(&again);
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
        Ok(())
    }

    /// 재질 유니폼 하나. 맵의 변환 행렬과 점의 배율은 재질 밖에서 온다.
    fn material_value<'a>(&'a self, m: &'a Material, name: &str) -> Option<std::borrow::Cow<'a, [f64]>> {
        if let Some(v) = m.values.get(name) {
            return Some(v.as_slice().into());
        }
        if name == "scale" {
            return Some(vec![self.drawing[1] as f64 * 0.5].into());
        }
        let map = if name == "uvTransform" { "map" } else { name.strip_suffix("Transform")? };
        let texture = self.textures.get(m.maps.get(map)?)?;
        Some(texture.matrix.as_slice().into())
    }

    fn material_texture(&self, m: &Material, name: &str) -> Option<&Texture> {
        self.textures.get(m.maps.get(name).or_else(|| m.textures.get(name))?)
    }

    fn class(&mut self, c: &Context) -> u32 {
        let key = (c.output, c.lights, c.fog, c.reach.is_some());
        let at = self.classes.iter().position(|k| *k == key);
        at.unwrap_or_else(|| {
            self.classes.push(key);
            self.classes.len() - 1
        }) as u32
    }

    pub(super) fn fail(&mut self, reason: String) {
        if !self.failures.contains_key(&reason) {
            eprintln!("웹 장면: {reason}");
        }
        *self.failures.entry(reason).or_default() += 1;
    }

    /// 물체와 재질의 조합에 맞는 셰이더 변형과 그 원문.
    fn variant<'a>(&self, c: &Context, d: &scn::Draw, m: &'a Material, slot: Slot) -> Result<(Params, &'a str, u64, Source), String> {
        let geometry = self.geometry.get(&d.geometry).ok_or("형상이 없습니다.")?;
        let instances = d.instances.map(|i| self.instances.get(&i).ok_or("인스턴스가 없습니다."));
        let instances = instances.transpose()?;
        let shadow = c.output.color.is_none();
        let lit = ["Standard", "Physical", "Lambert", "Phong"].iter().any(|k| m.kind.contains(k));
        let has = |name: &str| geometry.attributes.contains_key(name);
        let masked = m.masked;
        let side = slot.side;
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
            environment: lit && !shadow && c.reach.is_some(),
            maps,
            normals: has("normal"),
            colors: m.vertex_colors && !shadow,
            alphas: alphas && !shadow,
            flat: !shadow && (m.flat || lit && !has("normal") && !m.maps.contains_key("normalMap")),
            morph: geometry.morph.as_ref().map(|m| (m.count, m.stride)),
            double: side == Side::Double,
            flip: side == Side::Back,
            shadows: !shadow && c.lights.directional_shadows + c.lights.spot_shadows > 0,
            alpha_test: masked,
            opaque: m.opaque,
            points_uv: d.kind == Kind::Points && has("uv") && m.maps.contains_key("map"),
            coach: std::ptr::eq(geometry.layout, &COACH),
            size_attenuation: m.size_attenuation,
            depth_packing: shadow.then_some(3200),
            srgb_output: false,
            lights: c.lights,
            sharp: false,
        };
        let (from, mut source) = match custom {
            Some((from, source)) => (*from, source.clone()),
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
            if custom.is_none() {
                // three.js의 재질은 `STANDARD`를 정의에도 담아 오지만 원문의 첫 줄에 이미 있다.
                // 남기면 미리 만든 셰이더와 다른 것으로 본다.
                source.defines.remove("STANDARD");
            }
        }
        Ok((params, if own { &m.key } else { "" }, origin(from, &source), source))
    }

    /// 물체와 재질의 조합에 맞는 프로그램과 파이프라인.
    /// 셰이더가 뒤에서 만들어지는 중이면 `None`이다.
    fn prepare(&mut self, c: &Context, d: &scn::Draw, m: &Material, slot: Slot) -> Result<Option<Prepared>, String> {
        let (shadow, masked, side) = (c.output.color.is_none(), m.masked, slot.side);
        let topology = match d.kind {
            Kind::Mesh | Kind::Points => g::PrimitiveTopology::TriangleList,
            Kind::Segments => g::PrimitiveTopology::LineList,
            Kind::Line => g::PrimitiveTopology::LineStrip,
            Kind::Unknown => return Err("그리지 않는 종류".into()),
        };
        let (params, key, origin, source) = self.variant(c, d, m, slot)?;
        if !self.patient && !self.gpu.has(&params, origin) && !self.gpu.is_broken(&params, origin) {
            self.gpu.request(params, key, origin, source);
            return Ok(None);
        }
        let shader = self.gpu.shader(&params, key, origin, &source)?;
        let geometry = &self.geometry[&d.geometry];
        let instances = d.instances.map(|i| &self.instances[&i]);
        let inputs = self.gpu.shaders[shader]
            .program
            .attributes
            .iter()
            .map(|a| {
                let points = d.kind == Kind::Points;
                // 점 하나를 인스턴스마다 그릴 때는 모두 같은 정점을 읽는다.
                let step = |stride: u32| if points && d.instances.is_some() { 0 } else { stride };
                let plain = Input {
                    format: floats(4),
                    stride: 0,
                    offset: 0,
                    instanced: false,
                    from: Feed::Own,
                };
                let placed = Input {
                    format: floats(3),
                    stride: size_of::<Placed>() as u32,
                    instanced: true,
                    from: Feed::Instance,
                    ..plain
                };
                let name = a.name.as_str();
                match name {
                    "instanceMatrix" => return placed,
                    "instanceColor" => return Input { offset: 48, ..placed },
                    _ => {}
                }
                if let Some(s) = instances.and_then(|i| i.streams.get(name)).or_else(|| geometry.streams.get(name)) {
                    return Input {
                        format: floats(s.components),
                        stride: if s.instanced { s.components * 4 } else { step(s.components * 4) },
                        instanced: s.instanced || points,
                        ..plain
                    };
                }
                let fixed = geometry.layout.fields.iter().find(|f| f.0 == name);
                fixed.map_or(plain, |(_, format, at)| Input {
                    format: *format,
                    stride: step(geometry.layout.stride),
                    offset: *at,
                    instanced: points,
                    from: Feed::Vertex,
                })
            })
            .collect();
        // 세로를 뒤집어 그리므로 WebGL의 반시계 앞면이 시계 방향이 된다.
        let flipped = (side == Side::Back) != slot.mirrored;
        let pipeline = self.gpu.pipeline(State {
            shader,
            inputs,
            topology,
            front: if flipped { g::FrontFace::Ccw } else { g::FrontFace::Cw },
            cull: (side != Side::Double).then_some(g::Face::Back),
            depth: Some(if shadow {
                (true, g::CompareFunction::LessEqual)
            } else {
                (
                    m.depth_write && m.depth_test,
                    if m.depth_test {
                        m.depth_func
                    } else {
                        g::CompareFunction::Always
                    },
                )
            }),
            bias: match m.polygon_offset {
                Some([factor, units]) if !shadow => (units as i32, (factor as f32).to_bits()),
                // 한 겹인 지붕과 바닥이 제 그림자를 받지 않게 약 6 cm 물려 던진다.
                _ if shadow && !d.cast => (2400, 3f32.to_bits()),
                _ => (0, 0),
            },
            blend: if shadow { None } else { m.blend },
            writes: if m.color_write {
                g::ColorWrites::ALL
            } else {
                g::ColorWrites::empty()
            },
            color: c.output.color,
            samples: c.output.samples,
            fragment: !shadow || masked || custom_discards(&source, &m.kind),
        });
        Ok(Some(Prepared { shader, pipeline }))
    }

    /// 처음 나온 조합의 셰이더를 한꺼번에 번역한다. 하나씩 하면 새 장면의 첫 화면이 늦다.
    fn translate_new(&mut self, c: &Context, class: u32, list: &[(Arc<scn::Draw>, u32, Side)]) {
        if !self.patient {
            return;
        }
        let mut found = vec![];
        for (d, material, side) in list {
            let slot = Slot {
                draw: d.id,
                material: *material,
                class,
                side: *side,
                mirrored: d.world.determinant() < 0.,
            };
            if self.prepared.contains_key(&slot) {
                continue;
            }
            if let Some(m) = self.materials.get(material)
                && let Ok((params, key, origin, source)) = self.variant(c, d, m, slot)
            {
                found.push((params, key.to_string(), origin, source));
            }
        }
        if !found.is_empty() {
            self.gpu.translate_all(found.iter().map(|(p, k, o, s)| (p.clone(), k.as_str(), *o, s.clone())).collect());
        }
    }

    /// 그림을 또렷한 밉에서 읽는 짝. 처음이면 뒤에 부탁하고, 다 될 때까지는 `plain`으로 그린다.
    fn sharper(&mut self, c: &Context, d: &scn::Draw, slot: Slot, plain: Prepared) -> Prepared {
        if self.gpu.lacks_twin(plain.pipeline) {
            let made = self.materials.get(&slot.material).and_then(|m| self.variant(c, d, m, slot).ok());
            let what = made.map(|(params, key, origin, source)| (params, key.to_string(), origin, source));
            if let Some(what) = what {
                self.gpu.ask_twin(plain.pipeline, plain.shader, what);
            }
        }
        self.gpu.twin(plain.pipeline).map_or(plain, |(shader, pipeline)| Prepared { shader, pipeline })
    }

    fn item(&mut self, c: &mut Context, arena: &mut Arena, materials: &mut Map<(usize, u32), u32>, class: u32, d: &scn::Draw, material: u32, side: Side) -> Option<Item> {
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
                let made = match made {
                    Ok(Some(p)) => Some(p),
                    Ok(None) => {
                        // 다음 프레임에 다시 본다.
                        self.waiting += 1;
                        return None;
                    }
                    Err(e) => {
                        self.fail(e);
                        None
                    }
                };
                self.prepared.insert(slot, made.clone());
                made
            }
        }?;
        let ready = if c.sharp { self.sharper(c, d, slot, ready) } else { ready };
        let geometry = &self.geometry[&d.geometry];
        let instances = d.instances.and_then(|i| self.instances.get(&i));
        let copies = match instances {
            Some(i) => i.count,
            None => geometry.instances.unwrap_or(1),
        };
        let total = geometry.index.as_ref().map_or(geometry.vertices, |i| i.count);
        let (a, n) = geometry.range;
        let end = n.map_or(total, |n| (a + n).min(total));
        let range = match d.range {
            Some((s, n)) => (s.max(a), n.map_or(end, |n| (s + n).min(end))),
            None => (a, end),
        };
        if copies == 0 || range.0 >= range.1 {
            return None;
        }
        let runs = match instances {
            Some(Instances { parts: Some([seen, thrown]), .. }) => {
                let parts = if c.output.color.is_none() { thrown } else { seen };
                if parts.is_empty() {
                    return None;
                }
                parts.iter().map(|p| [p.indices, p.instances].map(|[from, to]| (from, to))).collect()
            }
            Some(i) if !i.clusters.is_empty() && d.culled => {
                let mut runs: Vec<(u32, u32)> = vec![];
                for (k, ball) in (0..copies).step_by(CLUSTER).zip(&i.clusters) {
                    if !c.frustum.sees(*ball, &d.world) {
                        continue;
                    }
                    let end = (k + CLUSTER as u32).min(copies);
                    match runs.last_mut() {
                        Some(last) if last.1 == k => last.1 = end,
                        _ => runs.push((k, end)),
                    }
                }
                if runs.is_empty() {
                    return None;
                }
                runs.into_iter().map(|copies| [range, copies]).collect()
            }
            _ => vec![[range, (0, copies)]],
        };
        let frame = match c.blocks.get(&ready.shader) {
            Some(at) => *at,
            None => {
                let at = arena.push(&c.block(&self.gpu, ready.shader));
                c.blocks.insert(ready.shader, at);
                at
            }
        };
        let shader = &self.gpu.shaders[ready.shader];
        let mine = match materials.get(&(ready.shader, material)) {
            Some(at) => *at,
            None => {
                let old = self.blocks.get(&material).and_then(|b| b.iter().find(|b| b.0 == ready.shader));
                let at = if let Some((_, block)) = old {
                    arena.push(block)
                } else {
                    let m = &self.materials[&material];
                    let block = shader.block(1, &|name| self.material_value(m, name));
                    let at = arena.push(&block);
                    self.blocks.entry(material).or_default().push((ready.shader, block));
                    at
                };
                materials.insert((ready.shader, material), at);
                at
            }
        };
        let model = c.view * d.world;
        let morph = geometry.morph.as_ref();
        let (placed, object) = arena.reserve(shader.program.blocks[2].size as usize);
        for (kind, slot) in &shader.objects {
            match kind {
                Object::Model => write(object, slot, &d.world.to_cols_array()),
                Object::ModelView => write(object, slot, &model.to_cols_array()),
                Object::Normal => {
                    let m = DMat3::from_mat4(model);
                    if m.determinant() != 0. {
                        write(object, slot, &m.inverse().transpose().to_cols_array());
                    }
                }
                Object::Receive => write(object, slot, &[d.receive as u8 as f64]),
                Object::Influences => write(object, slot, d.morph.as_deref().unwrap_or(&[])),
                Object::BaseInfluence => {
                    let sum: f64 = d.morph.iter().flatten().sum();
                    let relative = morph.is_some_and(|m| m.relative);
                    write(object, slot, &[if relative { 1. } else { 1. - sum }]);
                }
                Object::MorphSize => {
                    let size = morph.map_or([1, 1], |m| m.size);
                    write(object, slot, &size.map(f64::from));
                }
            }
        }
        let offsets = [frame, mine, placed];
        Some(Item {
            draw: d.id,
            pipeline: ready.pipeline,
            shader: ready.shader,
            offsets,
            keys: [
                c.environment.map_or(0, |e| e as u64 + 1),
                material as u64,
                match (morph, instances.filter(|i| i.morph.is_some() || i.poses.is_some())) {
                    (None, None) => 0,
                    _ => posed(d.instances, d.geometry),
                },
            ],
            geometry: d.geometry,
            instances: d.instances,
            runs,
        })
    }

    /// 받을 빛에 맞춘 항목을 `items`에 더한다. 지붕 없는 곳의 밤에, 등 밑에 다 들지 않은 차와 역만 안과 겉으로 나눈다.
    fn lit_items(&mut self, items: &mut Vec<Item>, (c, open): (&mut Context, Option<&mut Outdoors>), arena: &mut Arena, materials: &mut Map<(usize, u32), u32>, class: u32, d: &scn::Draw, material: u32, side: Side) {
        match (open, d.outside, d.night.as_deref()) {
            (Some(open), ..) if !d.sheltered => items.extend(self.item(&mut open.sky, arena, materials, class, d, material, side)),
            (Some(open), _, Some(night)) => {
                let eye = eye_height(&c.view);
                let shades: Vec<u8> = night.rising.iter().map(|r| (r.lamps(eye) * f64::from(scn::SHADES)).round() as u8).collect();
                if night.outside.is_empty() && shades.iter().all(|s| *s == scn::SHADES) {
                    items.extend(self.item(c, arena, materials, class, d, material, side));
                    return;
                }
                let mut made: Vec<(u8, Option<Item>)> = vec![];
                for (shade, parts) in lots(night, &shades) {
                    let at = made.iter().position(|m| m.0 == shade).unwrap_or_else(|| {
                        let light = if shade < scn::SHADES { open.shaded(c, shade) } else { &mut *c };
                        made.push((shade, self.item(light, arena, materials, class, d, material, side)));
                        made.len() - 1
                    });
                    items.extend(made[at].1.clone().and_then(|i| i.within(&parts)));
                }
                if !night.outside.is_empty() {
                    let sky = self.item(&mut open.sky, arena, materials, class, d, material, side);
                    items.extend(sky.and_then(|i| i.within(&night.outside)));
                }
            }
            (Some(open), Some(first), _) if d.shade < scn::SHADES => {
                let outside = self.item(open.shaded(c, d.shade), arena, materials, class, d, material, side);
                if first == 0 {
                    items.extend(outside);
                    return;
                }
                let count = self.geometry[&d.geometry].index.as_ref().map_or(0, |i| i.count);
                let inside = self.item(c, arena, materials, class, d, material, side);
                items.extend(inside.map(|i| i.over(count, count + first)));
                items.extend(outside.map(|i| i.over(count + first, 2 * count)));
            }
            _ => items.extend(self.item(c, arena, materials, class, d, material, side)),
        }
    }

    /// 앞 장에서 움직인 불투명한 물체면 그것을 다시 그릴 자료. 유리와 비처럼 깊이를 쓰지 않는 것은 뒤의 것을 따른다.
    fn mover(&self, moves: &Moves, item: &Item) -> Option<Mover> {
        let draw = self.draws.get(&item.draw)?;
        let id = item.keys[1] as u32;
        let (m, geometry) = (self.materials.get(&id)?, self.geometry.get(&item.geometry)?);
        if draw.kind != Kind::Mesh || !m.depth_write || !m.depth_test || m.kind == "ShaderMaterial" || geometry.morph.is_some() {
            return None;
        }
        let rail = Rail::of(&m.values).filter(|_| std::ptr::eq(geometry.layout, &COACH));
        let slid = rail.map(|now| [now, moves.slid.get(&id).copied().unwrap_or(now)]);
        let old = item.instances.and_then(|i| moves.before(i));
        let world = [draw.world, moves.worlds.get(&item.draw).copied().unwrap_or(draw.world)];
        let bent = moves.bent(item.geometry).filter(|_| std::ptr::eq(geometry.layout, &COACH));
        if old.is_none() && bent.is_none() && world[0] == world[1] && slid.is_none_or(|[now, old]| now == old) {
            return None;
        }
        let instances = item.instances.and_then(|i| self.instances.get(&i));
        let placed = instances.map(|i| {
            let now = (i.buffer.clone(), u64::from(i.first) * size_of::<Placed>() as u64);
            let then = old.as_ref().map_or_else(|| now.clone(), |o| (o.buffer.clone(), 0));
            [now, then]
        });
        let rider = match instances.and_then(|i| i.poses.as_ref()) {
            Some((_, now)) => {
                let stream = |name: &str| geometry.streams.get(name).map(|s| s.buffer.clone());
                let then = old.as_ref().and_then(|o| o.poses).unwrap_or(now);
                Some(([stream("riderBones")?, stream("riderWeights")?], [now.clone(), then.clone()]))
            }
            None => None,
        };
        Some(Mover {
            vertices: geometry.woven.clone(),
            bent: bent.cloned(),
            stride: geometry.layout.stride,
            base: geometry.base,
            index: geometry.index.as_ref().map(|i| (i.buffer.clone(), i.format, i.first)),
            placed,
            rider,
            rail: slid,
            world,
            // 이번 장에 다시 늘어놓지 않았으면 마디만 옮긴 것이다.
            named: old.as_ref().is_none_or(|o| o.named),
            runs: item.runs.clone(),
        })
    }

    /// 시간 방식으로 늘릴 본 화면이면, 밀지 않은 투영.
    fn straight(&self, p: &Pass) -> Option<DMat4> {
        let film = self.film.as_ref().filter(|_| p.name == "main" && p.target.is_none())?;
        let back = film.gather.as_ref()?.nudge().map(|v| -v);
        Some(nudged(&p.camera.projection, back, film.size))
    }

    /// 비와 눈, 창의 물방울. 빠르게 움직이지만 깊이도 벡터도 남기지 않아, 앞 장들과 섞으면 지워진다. 먼지는 끌린다.
    /// HDR에서는 빛나는 것의 표시를 늘리기 전의 그림에서 읽으므로, 먼지 뒤의 등이 비치지 않게 먼지를 거기 둔다.
    fn falls(&self, material: u32) -> bool {
        self.materials.get(&material).is_some_and(|m| m.airy && self.peak.is_none() || matches!(m.key.as_str(), "shader:weather-field" | "shader:weather-beads"))
    }

    /// 움직임 흐림에서 붙잡아 둘 글자판이나 신호기면 그 표시를 그릴 자료.
    fn held(&self, item: &Item) -> Option<Held> {
        let draw = self.draws.get(&item.draw)?;
        let m = self.materials.get(&(item.keys[1] as u32))?;
        let steady = blur::holds(m.steady, self.between.is_some())?;
        let geometry = self.geometry.get(&item.geometry)?;
        if draw.kind != Kind::Mesh || m.kind == "ShaderMaterial" || geometry.morph.is_some() {
            return None;
        }
        let instances = item.instances.and_then(|i| self.instances.get(&i));
        Some(Held {
            vertices: geometry.woven.clone(),
            stride: geometry.layout.stride,
            base: geometry.base,
            index: geometry.index.as_ref().map(|i| (i.buffer.clone(), i.format, i.first)),
            placed: instances.map(|i| (i.buffer.clone(), u64::from(i.first) * size_of::<Placed>() as u64)),
            world: draw.world,
            steady,
            runs: item.runs.clone(),
        })
    }

    fn sphere(&self, d: &scn::Draw) -> Option<[f64; 4]> {
        let instances = d.instances.and_then(|i| self.instances.get(&i));
        instances
            .and_then(|i| i.sphere)
            .or_else(|| self.geometry.get(&d.geometry)?.sphere)
    }

    /// `projectObject`와 렌더 목록 정렬.
    fn visible(&self, list: &[u32], camera: &DMat4, frustum: &Frustum) -> [Vec<u32>; 2] {
        let mut out = [vec![], vec![]];
        for id in list {
            let Some(d) = self.draws.get(id) else {
                continue;
            };
            let sphere = self.sphere(d);
            if d.culled && sphere.is_some_and(|s| !frustum.sees(s, &d.world)) {
                continue;
            }
            let Some(m) = self.materials.get(&d.material).filter(|m| m.visible) else {
                continue;
            };
            let s = sphere.unwrap_or([0.; 4]);
            let z = (*camera * d.world * DVec4::new(s[0], s[1], s[2], 1.)).z;
            let variant = d.instances.is_some();
            out[m.transparent as usize].push((d.group, d.order, m.rank, variant, z, d.object, *id));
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

    /// 지금 보이지 않는 하늘도 첫 화면에서 걸러 둔다. 갱구를 나설 때 하면 화면이 멈춘다.
    fn prepare_skies(&mut self, encoder: &mut g::CommandEncoder) {
        self.filters.apart = true;
        if self.streaming {
            self.receive_photos(true);
        }
        for (pixels, ready) in self.panoramas.values_mut().filter(|p| p.1.is_none()) {
            let size = (pixels.width, pixels.height, pixels.half);
            let source = texture::upload(&self.gpu.device, &self.gpu.queue, &mut self.mipper, size, &pixels.data, &Look::PANORAMA);
            let view = source.create_view(&Default::default());
            *ready = Some(self.filters.panorama(&mut self.gpu, encoder, &view, pixels.width));
        }
        let before = (self.environments.len(), self.skies.len());
        let skies: Vec<u32> = self.probes.values().filter(|p| p.kind == "equirect").map(|p| p.id).collect();
        for id in skies {
            self.environment(encoder, id);
        }
        // 다 쓴 화소는 놓는다. 승강장의 파노라마는 반사에만 쓰여 평면 텍스처도 필요 없다.
        let photos: Vec<u32> = self.pixels.iter().filter(|(id, p)| **id >= NATIVE && p.half).map(|(id, _)| *id).collect();
        for id in photos {
            if self.probes.get(&id).is_none_or(|_| self.environments.contains_key(&id)) {
                self.pixels.remove(&id);
                if id == HALL {
                    self.drop_flat(id);
                }
            }
        }
        // 땅속에서 시작하면 낮으로 보고 만들어 둔다. 셰이더도 함께 준비된다.
        if self.textures.contains_key(&DAY) && !SKIES.iter().any(|id| self.skies.contains_key(id)) {
            let main = self.passes.last().and_then(|p| p.background.as_ref());
            let shown = match main {
                Some(Background::Texture { texture, .. }) => *texture,
                _ => DAY,
            };
            self.sky(encoder, shown, None);
        }
        if before != (self.environments.len(), self.skies.len()) {
            self.gpu.turn(encoder);
        }
        self.filters.apart = false;
    }

    /// 주행 중에 찍은 역을 여러 프레임에 나눠 거른다. 다 거를 때까지 [`Self::frame`]이 역을 섞지 않는다.
    fn sift(&mut self, encoder: &mut g::CommandEncoder) {
        let Some((id, target)) = self.memory.waiting else {
            self.sifting = None;
            return;
        };
        // 찍는 프레임과 다시 찍을 것이 남은 동안은 기다린다.
        if !self.retry.is_empty() || self.passes.iter().any(|p| p.name == "probe") {
            self.sifting = None;
            return;
        }
        let Some(t) = self.targets.get(&target) else {
            return;
        };
        let mut work = match self.sifting.take() {
            Some(work) => work,
            None => {
                let (view, size) = (Filters::view(&t.texture), t.size[0]);
                self.filters.sifting(&mut self.gpu, encoder, &view, size)
            }
        };
        if self.filters.sift(&mut self.gpu, encoder, &mut work) {
            self.environments.insert(id, work.done());
        } else {
            self.sifting = Some(work);
        }
    }

    pub(super) fn filtered(&self, id: u32) -> bool {
        self.environments.contains_key(&id)
    }
    pub(super) fn is_patient(&self) -> bool {
        self.patient
    }

    fn environment(&mut self, encoder: &mut g::CommandEncoder, id: u32) -> Option<(u32, u32)> {
        if !self.environments.contains_key(&id) {
            let probe = self.probes.get(&id)?.clone();
            let made = match probe.kind.as_str() {
                "equirect" => {
                    let image = probe.image?;
                    let path = self.images.get(&image).and_then(|i| i.path.clone());
                    if let Some((_, Some(ready))) = path.as_ref().and_then(|p| self.panoramas.get(p)) {
                        let ready = ready.share();
                        let size = (ready.lods - 1, ready.size);
                        self.environments.insert(id, ready);
                        return Some(size);
                    }
                    let pixels = self.pixels.get(&image)?;
                    let width = pixels.width;
                    let size = (width, pixels.height, pixels.half);
                    let source = texture::upload(&self.gpu.device, &self.gpu.queue, &mut self.mipper, size, &pixels.data, &Look::PANORAMA);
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
                        "poseTexture" => {
                            let view = item.instances.and_then(|i| self.instances[&i].poses.as_ref());
                            (view.map_or(&blank.flat, |p| &p.1), &blank.sampler)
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
                    (Feed::Vertex, _) => &geometry.woven,
                    (Feed::Instance, Some(i)) => &i.buffer,
                    _ => instances
                        .and_then(|i| i.streams.get(name))
                        .or_else(|| geometry.streams.get(name))
                        .map_or(&self.blank.vertices, |s| &s.buffer),
                };
                if buffers.get(slot) != Some(&buffer) {
                    pass.set_vertex_buffer(slot as u32, buffer.slice(..));
                    buffers.resize(buffers.len().max(slot + 1), &self.blank.vertices);
                    buffers[slot] = buffer;
                }
            }
            let first = instances.map_or(0, |i| i.first);
            if !program.points
                && let Some(Indices { buffer, format, .. }) = &geometry.index
                && index != Some(buffer)
            {
                pass.set_index_buffer(buffer.slice(..), *format);
                index = Some(buffer);
            }
            for [(a, b), (from, to)] in &item.runs {
                let copies = first + from..first + to;
                if program.points {
                    let each = if item.instances.is_some() { copies } else { a + geometry.base..b + geometry.base };
                    pass.draw(0..6, each);
                } else if let Some(Indices { first, .. }) = &geometry.index {
                    pass.draw_indexed(a + first..b + first, geometry.base as i32, copies);
                } else {
                    pass.draw(a + geometry.base..b + geometry.base, copies);
                }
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

    fn scene_items(&mut self, encoder: &mut g::CommandEncoder, arena: &mut Arena, materials: &mut Map<(usize, u32), u32>, p: &Pass, output: Output) -> Vec<Item> {
        let (values, lights) = Self::pass_values(p);
        let mut values = values;
        // 점의 크기는 그리는 곳의 화소로 센다. 작은 타깃에서는 그만큼 크게 보인다.
        let size = match &p.target {
            Some(scn::PassTarget { viewport: Some([.., w, h]), .. }) => [*w as f64, *h as f64],
            Some(t) => self.target_size(t.id).unwrap_or(self.drawing).map(f64::from),
            None => self.drawing.map(f64::from),
        };
        values.insert("web_viewport".into(), size.to_vec());
        // 거울과 감시 화면은 다시 장면 안에 비치므로 흰색까지만 그린다.
        let wide = self.peak.is_some() && p.target.is_none();
        values.insert("web_wide".into(), vec![f64::from(u8::from(wide))]);
        let skin = self.skin && self.frame.high && p.target.is_none();
        values.insert("web_skin".into(), vec![f64::from(u8::from(skin))]);
        let [clouds @ .., under, open, dim, bright] = self.overcast;
        values.insert("web_clouds".into(), clouds.to_vec());
        values.insert("web_overcast".into(), vec![under, dim]);
        values.insert("web_overcastOpen".into(), vec![open, bright]);
        let reach = p.environment.and_then(|id| self.environment(encoder, id));
        if let Some((lod, _)) = reach {
            values.insert("web_envMapMaxLod".into(), vec![lod as f64]);
        }
        // 거울과 감시 화면은 늘리지 않는다.
        let sharp = self.native.bias != 0. && p.target.is_none();
        if sharp {
            values.insert(SHARP.into(), vec![f64::from(self.native.bias)]);
        }
        let floor = self.planar.as_ref().filter(|_| p.name == planar::PASS);
        let least = if floor.is_some() { self.grade.least().max(planar::LEAST) } else { self.grade.least() };
        // 거리에 따라 다른 모형은 본 화면의 눈으로 고른다. 뒤집힌 눈으로 고르면 본 화면의 것까지 바뀐다.
        let eye = floor.map_or(p.camera.world.w_axis.truncate(), |f| f.eye);
        let whole = p.camera.projection * p.camera.view;
        let whole = if floor.is_some() { planar::order(whole) } else { whole };
        let mut c = Context {
            values,
            view: p.camera.view,
            lights,
            frustum: Frustum::new(p.camera.projection * p.camera.view).over(least, &p.camera.projection, size[1]),
            fog: p.fog.is_some(),
            environment: p.environment.filter(|_| reach.is_some()),
            reach,
            output,
            sharp,
            blocks: Map::default(),
            table: vec![],
            numbers: vec![],
        };
        // 환경맵이 둘 다 있어야 셰이더가 같다.
        let sky = p.open.filter(|_| reach.is_some()).and_then(|o| Some((o, self.environment(encoder, o.environment)?)));
        let mut open = sky.map(|(o, reach)| Outdoors::new(&c, o, reach));
        let class = self.class(&c);
        let mut list = p.list.clone();
        self.add_native(&mut list, &p.hidden, p.camera.layers as u32, eye);
        let [solid, clear] = self.visible(&list, &whole, &c.frustum);
        let mut list = vec![];
        for id in solid.into_iter().chain(clear) {
            let d = self.draws[&id].clone();
            let m = &self.materials[&d.material];
            let sides: &[Side] = match m.side {
                Side::Double if m.transparent && !m.single_pass => &[Side::Back, Side::Front],
                Side::Front => &[Side::Front],
                Side::Back => &[Side::Back],
                Side::Double => &[Side::Double],
            };
            list.extend(sides.iter().map(|side| (d.clone(), d.material, *side)));
        }
        self.translate_new(&c, class, &list);
        let mut items = vec![];
        // 늘린 뒤에 그릴 것은 밀지 않은 투영으로 적는다. 투명한 것 가운데 늘 맨 뒤라 차례는 그대로다.
        let straight = self.straight(p);
        let (late, now): (Vec<_>, Vec<_>) = list.iter().partition(|l| straight.is_some() && self.falls(l.1));
        for (d, material, side) in now {
            self.lit_items(&mut items, (&mut c, open.as_mut()), arena, materials, class, d, *material, *side);
        }
        if let Some(straight) = straight.filter(|_| !late.is_empty()) {
            // 다음에 쓸 때 새 투영으로 다시 만든다.
            open.iter_mut().for_each(|o| o.shades.clear());
            for c in std::iter::once(&mut c).chain(open.as_mut().map(|o| &mut o.sky)) {
                c.values.insert("projectionMatrix".into(), straight.to_cols_array().to_vec());
                // 이미 화면 크기다.
                c.sharp = false;
                c.blocks.clear();
                c.table.clear();
                c.numbers.clear();
            }
            for (d, material, side) in late {
                self.lit_items(&mut items, (&mut c, open.as_mut()), arena, materials, class, d, *material, *side);
            }
        }
        items
    }

    fn shadow_items(&mut self, arena: &mut Arena, materials: &mut Map<(usize, u32), u32>, list: &[u32], v: &ShadowView, sunny: bool) -> Vec<Item> {
        let mut values = Values::new();
        values.insert("projectionMatrix".into(), v.projection.to_cols_array().to_vec());
        values.insert("viewMatrix".into(), v.view.to_cols_array().to_vec());
        let mut c = Context {
            values,
            view: v.view,
            lights: Lights::default(),
            frustum: Frustum::new(v.projection * v.view),
            fog: false,
            environment: None,
            reach: None,
            output: Output {
                color: None,
                samples: 1,
            },
            sharp: false,
            blocks: Map::default(),
            table: vec![],
            numbers: vec![],
        };
        let class = self.class(&c);
        let frustum = Frustum::new(v.projection * v.view);
        let mut throwers = vec![];
        for id in list {
            let Some(d) = self.draws.get(id) else {
                continue;
            };
            let Some(m) = self.materials.get(&d.material).filter(|m| m.visible) else {
                continue;
            };
            // 이어 붙인 지붕과 벽은 웹에서 그림자를 던지지 않는다. 그러면 햇빛이 승강장 지붕을
            // 지나 등과 안내판의 그림자만 바닥에 남으므로, 해가 비추는 곳에서는 함께 던진다.
            // 도시의 건물은 그림자를 받지 않지만 던지기는 한다.
            let city = m.key.starts_with("seoul-blocks");
            // 자갈의 돌은 틈의 그늘이 색에 이미 들어 있다. 던지게 하면 지도가 닿는 57 m 안에서만 바닥보다 조금 더 어둡다.
            let roof = sunny && m.vertex_colors && (d.receive || city) && !m.transparent && m.key != "seoul-terrain" && !m.gravel;
            if !(d.cast || roof) || d.culled && self.sphere(d).is_some_and(|s| !frustum.sees(s, &d.world)) {
                continue;
            }
            // 앞면 재질은 뒷면을 던져 자기 그림자를 줄인다.
            let side = m.shadow_side.unwrap_or(match m.side {
                Side::Front => Side::Back,
                Side::Back => Side::Front,
                Side::Double => Side::Double,
            });
            let (d, material) = (d.clone(), d.depth.unwrap_or(d.material));
            throwers.push((d, material, side));
        }
        self.translate_new(&c, class, &throwers);
        let mut items = vec![];
        for (d, material, side) in &throwers {
            items.extend(self.item(&mut c, arena, materials, class, d, *material, *side));
        }
        items.sort_by_key(|i| (i.pipeline, i.keys[1]));
        items
    }

    /// 하늘의 큐브를 마련한다. `second`는 그 위에 더하는 하늘이다.
    fn sky(&mut self, encoder: &mut g::CommandEncoder, id: u32, second: Option<u32>) -> Option<()> {
        self.sky_cube(encoder, id)?;
        let second = second.filter(|id| self.sky_cube(encoder, *id).is_some());
        if SKIES.contains(&id) && self.memory.sky != Some((id, second)) {
            self.memory.sky = Some((id, second));
            self.fold_rest();
        }
        Some(())
    }

    /// 그릴 하늘. `lent`면 큐브 대신 저녁의 환경맵에서 가장 또렷한 단계를 빌린다.
    fn sky_view(&self, id: u32, lent: bool) -> Option<g::TextureView> {
        if !lent {
            return self.skies.get(&id).cloned();
        }
        let sharp = g::TextureViewDescriptor {
            dimension: Some(g::TextureViewDimension::Cube),
            mip_level_count: Some(1),
            ..Default::default()
        };
        Some(self.environments.get(&id)?.texture.create_view(&sharp))
    }

    /// 큐브 하나가 50 MB라 보이는 하늘만 큐브로 둔다. 다른 하늘은 다시 푼 평면 텍스처가
    /// 올 때까지 큐브를 쥐고 있으므로, 곧바로 되돌아가도 기다리지 않는다.
    fn fold_rest(&mut self) {
        for other in SKIES {
            if !self.memory.shows(other) && self.skies.contains_key(&other) {
                self.fold_panorama(other);
            }
        }
    }

    fn sky_cube(&mut self, encoder: &mut g::CommandEncoder, id: u32) -> Option<()> {
        if !self.skies.contains_key(&id) {
            let view = self.textures.get(&id)?.view.clone();
            if view == self.blank.flat {
                return None;
            }
            let height = view.texture().height();
            let cube = self.filters.sky(&mut self.gpu, encoder, &view, height, id == DAY);
            self.skies.insert(id, cube);
            if id >= NATIVE {
                self.drop_flat(id);
            }
        }
        Some(())
    }

    /// 하늘의 평면 텍스처를 놓는다. 배경은 큐브만, 반사는 거른 환경맵만 읽는다.
    fn drop_flat(&mut self, id: u32) {
        let blank = self.blank_view();
        if let Some(t) = self.textures.get_mut(&id) {
            t.view = blank;
        }
    }

    /// 보이지 않는 하늘의 큐브를 다시 푼 평면 텍스처로 바꾸기 시작한다.
    pub(super) fn fold(&mut self, id: u32, pixels: texture::Pixels) {
        if !self.memory.shows(id) && self.skies.contains_key(&id) {
            let size = (pixels.width, pixels.height, pixels.half);
            let texture = texture::empty(&self.gpu.device, size, &Look::PANORAMA);
            self.memory.folding = Some(Fold { id, pixels, texture, rows: 0 });
        }
    }

    /// 한 프레임의 몫만 올린다. 16 MB를 한 번에 올리면 화면이 멈춘다. 그사이 다시 보이면 그만둔다.
    fn fold_on(&mut self) {
        let Some(mut f) = self.memory.folding.take().filter(|f| !self.memory.shows(f.id)) else {
            return;
        };
        f.rows += texture::write_rows(&self.gpu.queue, &f.texture, &f.pixels, f.rows, 32);
        if f.rows < f.pixels.height {
            self.memory.folding = Some(f);
        } else if let Some(t) = self.textures.get_mut(&f.id) {
            t.view = f.texture.create_view(&Default::default());
            self.skies.remove(&f.id);
            // 두 하늘을 함께 놓으면 뒤에 온 것이 먼저 것을 밀어낸다. 밀려난 것을 다시 부탁한다.
            self.fold_rest();
        }
    }

    /// `WebGLBackground`의 상자. 장면보다 먼저, 깊이 없이 그린다. `over`면 이미 그린 하늘에 더한다.
    fn background(&mut self, pass: &mut g::RenderPass, p: &Pass, (sky, intensity, tint, fade): (&g::TextureView, f64, [f64; 3], [f64; 2]), over: bool, output: Output) {
        let params = Params::background();
        let source = &LIBRARY.library["BackgroundCubeMaterial"];
        let shader = self.gpu.shader(&params, "", 0, source).unwrap_or_else(|e| panic!("{e}"));
        let inputs = self.gpu.shaders[shader]
            .program
            .attributes
            .iter()
            .map(|_| Input {
                format: floats(3),
                stride: 20,
                offset: 0,
                instanced: false,
                from: Feed::Own,
            })
            .collect();
        let plain = State {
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
        };
        let mut pipeline = self.gpu.pipeline(plain.clone());
        // 달리다가 하늘이 겹치기 시작할 때 만들면 화면이 멈추므로 첫 하늘과 함께 만든다.
        let added = self.gpu.pipeline(State { blend: Some(ADDED), ..plain });
        if over {
            pipeline = added;
        }
        let world = DMat4::from_translation(p.camera.world.w_axis.truncate());
        // 상자는 카메라를 따라다니므로 시점 행렬의 이동이 사라진다.
        let model = DMat4::from_mat3(DMat3::from_mat4(p.camera.view));
        let values = |name: &str| {
            Some(match name {
                "modelMatrix" => world.to_cols_array().to_vec(),
                "modelViewMatrix" => model.to_cols_array().to_vec(),
                "viewMatrix" => p.camera.view.to_cols_array().to_vec(),
                "projectionMatrix" => p.camera.projection.to_cols_array().to_vec(),
                "backgroundIntensity" => vec![intensity],
                "backgroundTint" => tint.to_vec(),
                "backgroundFade" => fade.to_vec(),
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
            let group = shader.bind(&self.gpu.device, k, &buffer, &|_| (sky, &self.blank.sampler));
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
        let gathers = |f: &Option<Film>| f.as_ref().is_some_and(|f| f.gather.is_some());
        let before = self.film.is_some().then(|| gathers(&self.film));
        let (high, wide) = (self.frame.quality != "low", self.peak.is_some());
        let mut deepen = None;
        loop {
            let way = if self.upscale == Upscale::Temporal && self.reach.is_none() { Upscale::Spatial } else { self.upscale };
            // 시간 방식은 여러 장이 표본을 대신한다.
            self.samples = if high && way != Upscale::Temporal { 4 } else { 1 };
            let stale = |f: &Film| (f.size, f.shown, f.samples, f.high, f.wide, f.way) != (inner, size, self.samples, high, wide, way);
            if self.film.as_ref().is_none_or(stale) {
                // 옛 그림과 확대기를 먼저 놓아 새것과 함께 쥐지 않는다. GPU가 앞 장을 끝내야 놓이므로, 화면 크기나 방식이
                // 바뀌는 드문 때에는 기다린다. 확대도 보간도 하지 않으면 기다리지 않는다.
                let heavy = self.between.is_some() || self.film.as_ref().is_some_and(|f| f.gather.is_some() || f.scaler.is_some());
                let turned = self.film.as_ref().is_some_and(|f| (f.shown, f.wide, f.way) != (size, wide, way));
                if let Some(between) = self.between.take() {
                    deepen = Some(between.spare());
                }
                let early = self.early.take().and_then(|made| made.join().ok());
                let old = self.film.take().map(Film::spare).or(early);
                if heavy && turned {
                    _ = self.gpu.device.poll(g::PollType::wait_indefinitely());
                }
                self.film = Some(Film::new(&self.gpu.device, &self.gpu.gate, inner, size, self.samples, high, wide, way, old));
            }
            if way != Upscale::Temporal || gathers(&self.film) {
                break;
            }
            // 된다고 답한 기기에서 만들지 못했다. 다시 묻지 않고 공간 방식으로 그린다.
            self.reach = None;
        }
        // 시간 방식을 켜거나 끄면 표본 수가 바뀌어 모든 재질의 파이프라인이 달라진다. 그 한 장은 물체를 빼지 않고 기다린다.
        let hurry = !self.patient && high && before.is_some_and(|b| b != gathers(&self.film));
        if hurry {
            self.patient(true);
        }
        if self.drawing != inner {
            // 점 크기가 그리는 높이를 따른다.
            self.drawing = inner;
            self.blocks.clear();
        }
        // 시간 방식은 흐린 앞 장을 쌓지 못하므로 그때는 흐리지 않는다.
        let gathering = gathers(&self.film);
        let blurs = self.blur && self.frame.high && !gathering;
        if blurs != self.smear.is_some() {
            self.smear = blurs.then(Blur::default);
        }
        // 크기나 형식이 바뀌면 새로 만들고, 그 한 장은 앞 장과 잇지 않는다.
        if !self.interpolate {
            self.between = None;
        } else if let Some(film) = &self.film
            && self.between.as_ref().is_none_or(|b| !b.fits(film.size, &film.output))
        {
            self.between = Between::new(&self.gpu.device, &self.gpu.gate, film.size, &film.output, deepen);
            self.interpolate = self.between.is_some();
        }
        if let Some(blur) = &mut self.smear {
            blur.between = self.between.is_some();
        }
        let follows = self.motion || blurs || gathering || self.between.is_some();
        if follows != self.moves.is_some() {
            self.moves = follows.then(Moves::default);
        }
        self.sharpen(self.patient && !hurry);
        self.sync_surfaces();
        self.receive_photos(false);
        self.pack_next();
        self.fold_on();
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        self.gpu.clock.begin(&mut encoder, self.gpu.profiler.is_some());
        if self.patient {
            self.prepare_skies(&mut encoder);
        }
        self.sift(&mut encoder);
        let mut arena = Arena::default();
        let mut materials = Map::default();
        let mut passes = std::mem::take(&mut self.passes);
        // 시간 방식은 본 화면만 장마다 화소 안에서 조금씩 밀어 그린다. 다 그리면 되돌린다.
        let nudge = self.film.as_mut().and_then(|f| f.gather.as_mut()).map(Gather::step);
        let straight = passes.last().map(|p| p.camera.projection);
        if let (Some(nudge), Some(main)) = (nudge, passes.last_mut()) {
            main.camera.projection = nudged(&main.camera.projection, nudge, inner);
        }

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
                // 해는 넓은 범위를, 역 안의 등은 좁은 범위를 비춘다.
                let sunny = l.kind != "spot" && s.camera.right.is_some_and(|r| r > 30.);
                let mut list = main.list.clone();
                self.add_native(&mut list, &main.hidden, main.camera.layers as u32, main.camera.world.w_axis.truncate());
                let items = self.shadow_items(&mut arena, &mut materials, &list, &v, sunny);
                shadow_jobs.push((l.id, items));
            }
        }
        for (_, items) in &mut shadow_jobs {
            self.make_ready(items);
        }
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
            mirrored: 0,
            skipped: BTreeMap::new(),
            waiting: 0,
            awaited: 0.,
            behind: false,
        };
        if !self.retry.is_empty() && !self.gpu.busy() {
            for p in std::mem::take(&mut self.retry) {
                let before = self.waiting;
                self.run(&mut encoder, &mut arena, &mut materials, &p, &maps, &mut stats);
                if self.waiting > before {
                    self.retry.push(p);
                }
            }
        }
        for p in passes.iter().filter(|p| !self.drawn || p.target.is_none()).collect::<Vec<_>>() {
            let before = self.waiting;
            self.run(&mut encoder, &mut arena, &mut materials, p, &maps, &mut stats);
            if p.name == planar::PASS
                && self.waiting == before
                && let Some(floor) = &mut self.planar
            {
                floor.ready = true;
            }
            if p.name == "probe" {
                let face = |p: &Pass| p.target.as_ref().map(|t| (t.id, t.face));
                self.retry.retain(|r| face(r) != face(p));
                if self.waiting > before {
                    self.retry.push(p.clone());
                }
            }
        }
        assert!(
            arena.data.len() as u64 <= Arena::LIMIT,
            "유니폼 {}MB가 한도를 넘었습니다.",
            arena.data.len() >> 20
        );
        self.uploads.push(&self.uniform, 0, &arena.data);
        // `encoder`의 바로 뒤에 이 차례로 보낸다.
        let mut after: Vec<g::CommandBuffer> = vec![];
        if let (Some(main), Some(straight)) = (passes.last(), straight) {
            let mut film = self.film.take().unwrap();
            film.deep = self.moves.is_some();
            let traced = self.trace(&mut encoder, main, film.size);
            let mut tracer = self.tracer.take();
            let eye = &main.camera;
            let lens = Lens { view: eye.view, projection: eye.projection, near: eye.near, far: eye.far };
            let floor = self.planar.as_ref().filter(|f| f.ready && self.has_target(FLOOR));
            let floor = floor.map(|f| Floor { plane: f.plane, image: self.target_view(FLOOR) });
            let mut wet = self.drops.take().map(|drops| (self.windscreen.take().unwrap_or_else(|| Windscreen::new(&self.gpu.device, &self.gpu.gate)), drops));
            let sky = main.environment.filter(|_| traced).and_then(|id| self.environments.get(&id)).map(|e| e.view.clone());
            let seen = tracer.as_deref().zip(sky.as_ref()).map(|(t, sky)| t.seen(sky));
            let shiny = self.shiny || seen.as_ref().is_some_and(|s| s.beside());
            let shine = (shiny && self.grade.reflections == 0).then_some((&lens, floor.as_ref(), seen.as_ref()));
            let steady = Lens { projection: straight, ..lens };
            // 시간 방식에서는 방울을 늘린 뒤에 얹는다.
            let mut late = if nudge.is_some() { wet.take() } else { None };
            let glass = wet.as_mut().map(|(windscreen, drops)| (windscreen, &lens, &**drops));
            // 켜는 순간에 셰이더를 만들어 두어, 달리다 터널에 들 때 멈추지 않는다.
            if self.shafts && self.frame.high {
                self.air.get_or_insert_with(|| Shafts::new(&self.gpu.device, &self.gpu.gate));
            } else {
                self.air = None;
            }
            let beam = self.air.as_ref().and_then(|_| Beam::new(main, film.size, self.wet));
            let air = match (&mut self.air, &beam) {
                (Some(air), Some(beam)) => self.shadows.get(&beam.map).map(|(_, map)| (air, beam, map)),
                _ => None,
            };
            // 흐리려면 벡터가 먼저 있어야 하므로 `light`가 함께 그린다.
            let smears = self.smear.is_some();
            let blur = self.moves.as_mut().zip(self.smear.as_mut()).map(|(moves, blur)| (moves, blur, &lens, self.cabin.as_ref()));
            let scene = film.light(&mut self.gpu, &mut encoder, &self.frame, shine, air, blur, glass);
            if let Some(moves) = self.moves.as_mut().filter(|_| !smears) {
                let stamp = self.gpu.stamp("움직임");
                moves.draw(&self.gpu.device, &self.gpu.gate, stamp, &mut encoder, &film.flat_depth, film.size, &steady, nudge.unwrap_or_else(|| first(film.samples)));
            }
            let peak = self.peak.unwrap_or(1.);
            // 시간 방식에서는 `grow`가, 아니면 `develop`이 그늘을 한 번만 그린다. `lens`는 깊이처럼 밀려 있다.
            let rays = tracer.as_deref_mut().filter(|_| traced).map(|t| (t, &lens));
            let motion = self.moves.as_ref().and_then(|m| Some((m.texture()?, m.cut)));
            if let (Some(nudge), Some((motion, cut))) = (nudge, motion) {
                after.extend(film.grow(&mut self.gpu, &mut encoder, &self.frame, eye.near, eye.far, &scene, motion, nudge, cut, rays));
                // 확대기의 명령 뒤에 와야 하므로 따로 적는다.
                let mut tail = self.gpu.device.create_command_encoder(&Default::default());
                let scene = film.gather.as_ref().map_or(scene, |g| g.grown.clone());
                // 앞유리의 방울에 비치도록 비를 먼저 그린다.
                if let Some(gather) = film.gather.as_mut().filter(|_| !self.over.is_empty()) {
                    let stamp = self.gpu.stamp("비");
                    let mut pass = gather.over(&self.gpu.device, &self.gpu.gate, stamp.as_ref(), &mut tail, &film.flat_depth);
                    self.encode(&mut pass, &self.over);
                }
                if let Some((windscreen, drops)) = &mut late {
                    windscreen.draw(&mut self.gpu, &mut tail, &scene, &film.flat_depth, film.shown, &steady, drops);
                }
                film.develop(&mut self.gpu, &mut tail, &self.frame, eye.near, eye.far, &scene, nudge, peak, None);
                after.push(tail.finish());
            } else {
                after.extend(film.develop(&mut self.gpu, &mut encoder, &self.frame, eye.near, eye.far, &scene, [0.; 2], peak, rays));
            }
            // 톤 곡선과 확대까지 끝난 그림에서 만든다. 깊이와 벡터는 장면을 그린 크기 그대로다.
            if let (Some(between), Some((motion, cut))) = (&mut self.between, motion) {
                after.extend(between.encode(&self.gpu.device, &film.flat_depth, motion, &steady, nudge.unwrap_or_default(), self.clock, cut));
            }
            if let Some((windscreen, _)) = late.or(wet) {
                self.windscreen = Some(windscreen);
            }
            self.tracer = tracer;
            self.film = Some(film);
        }
        if let (Some(straight), Some(main)) = (straight, passes.last_mut()) {
            main.camera.projection = straight;
        }
        self.passes = passes;
        self.drawn = true;
        let uploads = self.uploads.flush(&self.gpu.device);
        let commands = encoder.finish();
        // 다른 스레드가 이 프레임과 함께 그리는 그림은 기록을 다 마친 뒤에 받아야 기다림이 가장 짧다.
        if let Some(late) = self.native.late.take() {
            let start = std::time::Instant::now();
            stats.behind = !late.finish(&mut |texture, rect, pixels| self.write_texture(texture, rect, pixels));
            stats.awaited = start.elapsed().as_secs_f64() * 1e3;
        }
        let film = self.film.as_ref().filter(|_| !after.is_empty());
        let scaler = film.and_then(|f| f.scaler.clone());
        let gather = film.and_then(|f| f.gather.as_ref()).map(Gather::held);
        let between = self.between.as_ref().map(Between::held);
        self.gpu.gate.send(&self.gpu.queue, uploads.into_iter().chain([commands]).chain(after));
        // wgpu의 명령은 텍스처와 확대기를 붙잡지 않는다. 크기가 바뀌어 필름이 바뀌어도 GPU가 끝낼 때까지 살려 둔다.
        if scaler.is_some() || gather.is_some() || between.is_some() {
            self.gpu.queue.on_submitted_work_done(move || drop((scaler, gather, between)));
        }
        if let Some(tracer) = &mut self.tracer {
            tracer.sent(&self.gpu.queue);
        }
        // 확대한 그림 위에 덮어야 하므로 따로 보낸다.
        if self.motion_shown
            && let (Some(moves), Some(film)) = (&mut self.moves, &self.film)
        {
            let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
            moves.show(&self.gpu.device, &self.gpu.gate, &mut encoder, &film.output);
            self.gpu.gate.submit(&self.gpu.queue, encoder);
        }
        self.gpu.clock.sent();
        stats.skipped = self.failures.clone();
        stats.waiting = std::mem::take(&mut self.waiting);
        self.late = stats.waiting > 0;
        if hurry || self.streaming && self.patient {
            self.patient(false);
        }
        stats
    }

    /// 파이프라인을 만든다. 기다리지 않을 때는 아직 없는 것을 이번 프레임에서 뺀다.
    fn make_ready(&mut self, items: &mut Vec<Item>) {
        if self.patient {
            self.gpu.compile();
            return;
        }
        self.gpu.advance();
        let all = items.len();
        items.retain(|i| self.gpu.is_ready(i.pipeline));
        self.waiting += all - items.len();
    }

    /// 거짓이면 처음 보는 셰이더를 다른 스레드에서 만들고, 준비될 때까지 그 물체만 건너뛴다.
    /// 주행 중에 화면이 멈추지 않게 한다. 캡처와 첫 화면은 기본값인 참으로 그린다.
    pub fn patient(&mut self, on: bool) {
        if on {
            self.gpu.receive(true);
        }
        self.patient = on;
    }

    fn run(&mut self, encoder: &mut g::CommandEncoder, arena: &mut Arena, materials: &mut Map<(usize, u32), u32>, p: &Pass, maps: &[(String, u32)], stats: &mut Stats) {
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
        let mut items = self.scene_items(encoder, arena, materials, p, output);
        self.make_ready(&mut items);
        for item in &items {
            self.bind(item, maps);
        }
        if p.name == "main"
            && let Some(mut moves) = self.moves.take()
        {
            moves.list = items.iter().filter_map(|i| self.mover(&moves, i)).collect();
            self.moves = Some(moves);
            if let Some(mut blur) = self.smear.take() {
                blur.list = items.iter().filter_map(|i| self.held(i)).collect();
                self.smear = Some(blur);
            }
        }
        if p.name == "main" {
            let polish = |i: &Item| self.materials.get(&(i.keys[1] as u32)).map_or(0., |m| {
                // Puddles mirror as well, on ground and roads in the rain.
                ["polish", "precipitation", "roadRain"].iter().filter_map(|name| m.values.get(*name)).fold(0f64, |a, v| a.max(v[0]))
            });
            self.shiny = items.iter().any(|i| polish(i) > 0.);
            stats.draws = items.len();
            stats.triangles = items
                .iter()
                .flat_map(|i| &i.runs)
                .map(|[range, copies]| (range.1 - range.0) as u64 / 3 * (copies.1 - copies.0) as u64)
                .sum();
        } else if p.name == planar::PASS {
            stats.mirrored = items.len();
        }
        let sky = match &p.background {
            Some(Background::Texture { texture, second, tint, fade }) => {
                let (second, tint, fade) = (*second, *tint, *fade);
                let low = self.frame.quality == "low";
                let (cube, other) = cubes(low, *texture, second.map(|s| s.0));
                self.sky(encoder, cube, other).map(|_| (*texture, second, tint, fade, low && second.is_some()))
            }
            _ => None,
        };
        let clear = match &p.background {
            Some(Background::Color { color }) => *color,
            _ => [0.; 3],
        };
        if self.straight(p).is_some() {
            let (over, rest): (Vec<_>, Vec<_>) = items.into_iter().partition(|i| self.falls(i.keys[1] as u32));
            (self.over, items) = (over, rest);
        }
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
            if let Some((id, second, tint, fade, lends)) = sky {
                if let Some(view) = self.sky_view(id, lends && id == DUSK) {
                    self.background(&mut pass, p, (&view, p.background_intensity, tint, fade), false, output);
                }
                if let Some((id, light)) = second
                    && let Some(view) = self.sky_view(id, lends && id == DUSK)
                {
                    self.background(&mut pass, p, (&view, light, [1.; 3], [0.; 2]), true, output);
                }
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

    /// 마지막으로 그린 장과 그 앞 장의 가운데. [`Self::output`]과 같은 형식이다. 두 장이 이어지지 않으면 없다.
    pub fn between(&self) -> Option<&g::Texture> {
        self.between.as_ref()?.picture()
    }

    /// 보간기와 그 그림을 놓는다. 다음 장을 그리지 않는 동안 끌 때 부른다. 다시 켜면 새로 잇는다.
    pub fn drop_between(&mut self) {
        (self.interpolate, self.between) = (false, None);
    }

    /// 가운데 장을 만드는 데 GPU가 쓴 ms. 잰 것이 있을 때 한 번만 준다.
    pub fn between_took(&mut self) -> Option<f64> {
        self.between.as_mut()?.took()
    }

    /// 공간 방식의 확대에 GPU가 마지막으로 쓴 ms. 확대는 톤 곡선 뒤에 따로 돌아 `Gpu::clock`에 들지 않는다. 늘리지 않으면 0이다.
    pub fn enlarging(&self) -> f64 {
        self.film.as_ref().and_then(|f| f.scaler.as_ref()).map_or(0., |s| s.took())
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

    pub(crate) fn read(&self, texture: &g::Texture, texel: u32) -> Vec<u8> {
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
        self.gpu.gate.submit(&self.gpu.queue, encoder);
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

    /// [`Self::peak`]로 그린 화면에서 흰색보다 밝은 곳을 붉게, 나머지를 어둡게 칠해 읽는다.
    /// 붉은 정도가 넘친 만큼이다. 그림 파일로는 그 밝기를 볼 수 없어 자리만 확인한다.
    pub fn beyond_white(&self) -> Vec<u8> {
        let peak = self.peak.expect("넓은 밝기로 그려야 합니다.");
        // 디더가 더하는 만큼은 넘친 것이 아니다.
        let most = 1.055 * peak.powf(1. / 2.4) - 0.055 - 1.01;
        let data = self.read(self.output().expect("먼저 그려야 합니다."), 8);
        let value = |b: &[u8]| f64::from(texture::from_half(u16::from_le_bytes([b[0], b[1]])));
        data.chunks_exact(8)
            .flat_map(|p| {
                let c = [value(&p[..2]), value(&p[2..4]), value(&p[4..6])];
                let over = c.into_iter().fold(0., f64::max) - 1.01;
                if over > 0. {
                    [(96. + 159. * (over / most).min(1.)) as u8, 0, 0, 255]
                } else {
                    let grey = ((c[0] + c[1] + c[2]) / 3. * 110.).clamp(0., 110.) as u8;
                    [grey, grey, grey, 255]
                }
            })
            .collect()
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

    /// 앱에 든 목록의 셰이더를 다른 스레드에서 미리 만든다. 앱을 열자마자 한 번 부른다.
    pub fn warm(&mut self) {
        self.warm_for(super::warm::Origin::Native, false);
    }

    /// 지금 화질의 것을 먼저 만들고 다른 화질의 것을 이어서 만든다. [`Self::loading`]은 앞의 것만
    /// 센다. 화질을 바꿀 때 화면이 멈추지 않게 한다.
    pub fn warm_for(&mut self, from: super::warm::Origin, low: bool) {
        self.warmed[usize::from(low)] = true;
        self.gpu.warmer.start(&self.gpu.device, &self.gpu.gate, super::warm::order(from, low));
        if self.film.is_none() && self.early.is_none() {
            // 스레드를 띄우지 못하면 첫 필름이 만든다.
            self.early = film::ahead(&self.gpu.device, &self.gpu.gate, !low).ok();
        }
    }

    /// 주행 중에 화질을 바꾸기 전에 그 화질의 셰이더를 만든다. 다 되어 바꿔도 빠지는 물체가 없으면
    /// 참이다. 그때까지 프레임마다 다시 부른다.
    pub fn warm_quality(&mut self, low: bool) -> bool {
        if !std::mem::replace(&mut self.warmed[usize::from(low)], true) {
            let [entries, _] = super::warm::order(super::warm::Origin::Native, low);
            self.gpu.warmer.start(&self.gpu.device, &self.gpu.gate, [entries, vec![]]);
        }
        self.gpu.warmer.left() == 0
    }

    /// 웹 장면 묶음을 창에 이어 그리는 자리가 부른다. 셰이더를 미리 만들고, 새 장면의 첫 화면만
    /// 기다린다. 그 뒤에 처음 나온 셰이더는 준비될 때까지 그 물체를 건너뛴다.
    pub fn live(&mut self) {
        self.streaming = true;
        for (_, path) in super::frame::PANORAMAS {
            self.photos().request(path);
        }
        self.warm_for(super::warm::Origin::Packets, false);
    }

    /// 아직 건너뛰는 것이 있어, 장면이 그대로여도 다시 그려야 한다.
    pub fn unfinished(&self) -> bool {
        self.late || !self.retry.is_empty() || !self.wanted.is_empty() || self.memory.waiting.is_some()
    }

    /// 시간 방식이 아직 한 바퀴를 모으지 못했거나 광선에 담을 것, 또렷한 짝이 남았다. 장면이 멈춰 있어도 더 그려야 고와진다.
    pub fn settling(&self) -> bool {
        self.gpu.makes_twins() || self.tracer.as_ref().is_some_and(|t| !t.settled()) || self.film.as_ref().and_then(|f| f.gather.as_ref()).is_some_and(|g| g.settling() || self.late)
    }

    pub fn profile(&mut self, on: bool) {
        self.gpu.profiler = on.then(|| Profiler::new(&self.gpu.device, &self.gpu.queue)).flatten();
    }

    /// 앱이 화면을 떠날 때 닫고 돌아오면 여는 문. 다른 스레드가 장면을 만드는 동안에도 쓴다.
    pub fn gate(&self) -> std::sync::Arc<super::gate::Gate> {
        self.gpu.gate.clone()
    }

    pub fn wait(&self) {
        self.gpu.device.poll(g::PollType::wait_indefinitely()).unwrap();
    }
}

/// 배경에 큐브로 둘 하늘과 그 위에 더할 하늘. 화질 낮음은 겹치는 동안 저녁의 하늘을 늘 들고 있는 환경맵에서 빌려
/// (`sky_view`) 큐브가 늘지 않는다. 그 환경맵은 한 면이 256이고, 저녁의 그림이 1024×512라 또렷하기가 거의 같다.
fn cubes(low: bool, id: u32, second: Option<u32>) -> (u32, Option<u32>) {
    match second {
        Some(other) if low && id == DUSK => (other, None),
        Some(DUSK) if low => (id, None),
        _ => (id, second),
    }
}

/// 고친 깊이 재질이 화소를 버리는지. 버리지 않으면 깊이만 쓴다.
fn custom_discards(source: &Source, kind: &str) -> bool {
    kind == "MeshDepthMaterial" && source.fragment.contains("discard")
}

#[cfg(test)]
mod tests {
    use super::*;
    use seoul_port::model::Rising;

    /// 화질 낮음은 하늘이 겹치는 동안에도 큐브를 한 장만 두고, 높은 화질은 전과 같이 두 장을 둔다.
    #[test]
    fn low_quality_keeps_one_sky_cube() {
        let [day, dusk, dark] = SKIES;
        assert_eq!(dusk, DUSK);
        for low in [false, true] {
            assert!(SKIES.iter().all(|id| cubes(low, *id, None) == (*id, None)));
        }
        for (from, to, kept) in [(day, dusk, day), (dusk, dark, dark)] {
            assert_eq!(cubes(false, from, Some(to)), (from, Some(to)));
            assert_eq!(cubes(true, from, Some(to)), (kept, None));
        }
    }

    /// 밤에 지붕 없는 곳의 것은 환경맵과 하늘빛만 다르게 받고, 원래의 값은 그대로다.
    #[test]
    fn the_open_changes_only_its_own_light() {
        let values = Values::from(
            [("envMapIntensity", vec![0.0726]), ("hemisphereLights[0].skyColor", vec![0.1; 3]), ("hemisphereLights[0].groundColor", vec![0.02; 3]), ("fogDensity", vec![0.001])]
                .map(|(k, v)| (k.to_string(), v)),
        );
        let hall = Context {
            values,
            view: DMat4::IDENTITY,
            lights: Lights::default(),
            frustum: Frustum::new(DMat4::IDENTITY),
            fog: true,
            environment: Some(1),
            reach: Some((5, 256)),
            output: Output { color: None, samples: 1 },
            sharp: false,
            blocks: Map::default(),
            table: vec![],
            numbers: vec![],
        };
        let open = hall.in_the_open(&scn::Open { environment: 9, intensity: 0.12, glow: [0.2, 0.1, 0.], lit: [0.; 3] }, (4, 128));
        assert_eq!((open.environment, open.reach), (Some(9), Some((4, 128))));
        assert_eq!((open.values["envMapIntensity"][0], open.values["fogDensity"][0]), (0.12, 0.001));
        let near = |name: &str, want: [f64; 3]| open.values[name].iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-12);
        assert!(near("hemisphereLights[0].skyColor", [0.3, 0.2, 0.1]) && near("hemisphereLights[0].groundColor", [0.12, 0.07, 0.02]));
        assert_eq!((hall.values["envMapIntensity"][0], hall.values["hemisphereLights[0].skyColor"][0]), (0.0726, 0.1));
    }

    /// 비치는 구름의 세기는 환경맵의 세기와 늘 같은 비율로 옮겨 간다. 트인 곳에는 구름의 몫이 다 들고, 역의 그림에는 들지 않는다.
    #[test]
    fn the_clouds_fade_with_the_picture_they_cover() {
        let hall = Context {
            values: Values::from([("envMapIntensity", vec![0.8]), ("web_overcast", vec![0.25, 1.]), ("web_overcastOpen", vec![0.9, 1.])].map(|(k, v)| (k.to_string(), v))),
            view: DMat4::IDENTITY,
            lights: Lights::default(),
            frustum: Frustum::new(DMat4::IDENTITY),
            fog: true,
            environment: Some(1),
            reach: Some((5, 256)),
            output: Output { color: None, samples: 1 },
            sharp: false,
            blocks: Map::default(),
            table: vec![],
            numbers: vec![],
        };
        let light = scn::Open { environment: 9, intensity: 0.12, glow: [0.2, 0.1, 0.], lit: [0.; 3] };
        assert_eq!(hall.in_the_open(&light, (4, 128)).values["web_overcast"], [0.9, 1.]);
        for k in 0..=16 {
            let c = hall.beside_the_lamps(&light, (4, 128), f64::from(k) / 16.);
            let (cover, whole) = if c.environment == Some(9) { (0.9, 0.12) } else { (0.25, 0.8) };
            let now = &c.values["web_overcast"];
            assert_eq!(now[0], cover, "{k}");
            assert!((now[1] - c.values["envMapIntensity"][0] / whole).abs() < 1e-12, "{k}: {now:?}");
        }
    }

    /// 역에 드는 동안 겉이 받는 빛은 밤하늘의 빛에서 역의 빛으로 고르게 옮겨 가고, 하늘빛은 낮으로 보일 만큼 밝아지지 않는다.
    #[test]
    fn the_lamps_take_over_evenly() {
        let hall = Context {
            values: Values::from([("envMapIntensity", vec![0.8]), ("hemisphereLights[0].skyColor", vec![0.1; 3]), ("hemisphereLights[0].groundColor", vec![0.02; 3])].map(|(k, v)| (k.to_string(), v))),
            view: DMat4::IDENTITY,
            lights: Lights::default(),
            frustum: Frustum::new(DMat4::IDENTITY),
            fog: true,
            environment: Some(1),
            reach: Some((5, 256)),
            output: Output { color: None, samples: 1 },
            sharp: false,
            blocks: Map::default(),
            table: vec![],
            numbers: vec![],
        };
        let lit = [0.774, 0.665, 0.421];
        // 트인 곳과 굴 어귀.
        for glow in [[0.174, 0.146, 0.111], [0.744, 0.639, 0.405]] {
            let mut open = Outdoors::new(&hall, scn::Open { environment: 9, intensity: 0.12, glow, lit }, (4, 128));
            let mut last: Option<[f64; 2]> = None;
            for shade in 0..=scn::SHADES {
                let share = f64::from(shade) / f64::from(scn::SHADES);
                let c = open.shaded(&hall, shade);
                let of = |name: &str, k: usize| c.values.get(name).map_or(0., |v| v[k]);
                for k in 0..3 {
                    let up = of("hemisphereLights[0].skyColor", k) + of("ambientLightColor", k) + lit[k] * (2. * share - 1.).max(0.);
                    let want = 0.1 + glow[k] * (1. - share) + lit[k] * share;
                    assert!((up - want).abs() < 1e-9, "{shade} {k}: {up} {want}");
                }
                assert!(of("hemisphereLights[0].skyColor", 1) < 0.48, "{shade}");
                // 비치는 그림의 세기: 역의 것과 밤하늘의 것. 한 단계에 끊기지 않는다.
                let shine = of("envMapIntensity", 0);
                let now = match (c.environment, c.reach) {
                    (Some(1), Some((5, 256))) => [shine, 0.],
                    (Some(9), Some((4, 128))) => [0., shine],
                    other => panic!("{shade}: {other:?}"),
                };
                if let Some(last) = last {
                    assert!((0..2).all(|k| (now[k] - last[k]).abs() < 0.03), "{shade}: {last:?} {now:?}");
                }
                last = Some(now);
            }
            assert!(last.is_some_and(|l| (l[0] - 0.8).abs() < 1e-9));
        }
        assert!(!hall.values.contains_key("ambientLightColor"));
    }

    /// 화면에 든 묶음과 역의 안, 겉이 겹치는 곳만 그리고, 둘을 합치면 빠지거나 겹치는 것이 없다.
    #[test]
    fn both_sides_of_a_station_make_up_the_whole() {
        let part = |indices, instances| Part { indices, instances };
        let inside = [part([0, 36], [0, 10]), part([18, 24], [10, 20])];
        let outside = [part([0, 18], [10, 20]), part([24, 36], [10, 20])];
        let runs = [[(0, 36), (0, 8)], [(0, 36), (8, 16)]];
        assert_eq!(shared(&runs, &inside), [[(0, 36), (0, 8)], [(0, 36), (8, 10)], [(18, 24), (10, 16)]]);
        assert_eq!(shared(&runs, &outside), [[(0, 18), (10, 16)], [(24, 36), (10, 16)]]);
        let sum = |list: &[[(u32, u32); 2]]| list.iter().map(|[a, b]| (a.1 - a.0) * (b.1 - b.0)).sum::<u32>();
        assert_eq!(sum(&shared(&runs, &inside)) + sum(&shared(&runs, &outside)), sum(&runs));
        assert!(shared(&runs[..1], &outside).is_empty());
    }

    /// 눈이 낮으면 역 전체를 한 번에 그리고, 높으면 등의 몫이 같은 것끼리 묶는다. 비치는 것은 차례를 지킨다.
    #[test]
    fn what_the_eye_rises_above_keeps_its_place() {
        let part = |from, to| Part { indices: [from, to], instances: [0, 1] };
        let rising = |parts| Rising { parts, from: 10., to: 20., least: 0. };
        let solid = NightParts { inside: vec![part(0, 30)], outside: vec![], rising: vec![rising(vec![part(30, 60)]), rising(vec![part(60, 90)])], ordered: false };
        assert_eq!(lots(&solid, &[64, 64]), [(64, vec![part(0, 90)])]);
        assert_eq!(lots(&solid, &[0, 64]), [(64, vec![part(0, 30), part(60, 90)]), (0, vec![part(30, 60)])]);
        let clear = NightParts { inside: vec![part(6, 12), part(18, 24)], outside: vec![], rising: vec![rising(vec![part(0, 6), part(12, 18)])], ordered: true };
        assert_eq!(lots(&clear, &[8]), [(8, vec![part(0, 6)]), (64, vec![part(6, 12)]), (8, vec![part(12, 18)]), (64, vec![part(18, 24)])]);
    }

    /// 보는 행렬에서 바로 셈한 눈의 높이는 뒤집어 얻은 것과 같다. 거울의 눈도 그렇다.
    #[test]
    fn the_height_of_the_eye_comes_from_its_view() {
        let world = DMat4::from_translation(DVec3::new(120., 37.5, -80.)) * DMat4::from_rotation_y(0.7) * DMat4::from_rotation_x(-0.4);
        assert!((eye_height(&world.inverse()) - 37.5).abs() < 1e-9);
        let mirror = DMat4::from_scale(DVec3::new(1., -1., 1.));
        assert!((eye_height(&(mirror * world).inverse()) + 37.5).abs() < 1e-9);
    }

    #[test]
    fn clusters_hold_every_instance() {
        let at = |x: f32| {
            let mut m = PLACED;
            (m[0], m[9]) = (2., x);
            m
        };
        let list: Vec<Placed> = (0..20).map(|k| at(k as f32 * 10.)).collect();
        let made = clusters(&list, Some([1., 0., 0., 3.]));
        assert_eq!(made.len(), 3);
        for (k, m) in list.iter().enumerate() {
            let [x, y, z, r] = made[k / CLUSTER];
            // 중심은 2배로 늘어난 축을 따라 옮겨지고 반지름도 2배다.
            let centre = DVec3::new(m[9] as f64 + 2., 0., 0.);
            assert!(centre.distance(DVec3::new(x, y, z)) + 6. <= r);
        }
        assert!(clusters(&list[..15], Some([0., 0., 0., 1.])).is_empty());
        assert!(clusters(&list, None).is_empty());
    }

    #[test]
    fn the_key_of_a_pose_names_its_draw_and_shape() {
        for (instances, geometry) in [(None, 0), (Some(7), 3), (Some(NATIVE + 5), NATIVE + 9), (Some(u32::MAX), u32::MAX - 1)] {
            let key = posed(instances, geometry);
            assert_ne!(key, 0);
            assert_eq!(pose_of(key), (instances.unwrap_or(0), geometry));
        }
    }
}
