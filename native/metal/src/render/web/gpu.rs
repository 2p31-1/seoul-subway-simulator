//! 번역한 프로그램을 wgpu 파이프라인과 바인드 그룹으로 묶는다.
use super::{
    bias::{Ask, Maker},
    glsl::{self, Dimension, Scalar, Slot},
    profile::{Clock, Profiler, Stamp},
    program::{Params, Source},
    ready::translate,
    warm::{Builder, Entry, Made, Memo, Warmer},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};
use wgpu::{self as g, util::DeviceExt};

/// 번호를 열쇠로 쓰는 표의 해시. 그리기마다 여러 번 찾으므로 기본 해시보다 가벼워야 한다.
#[derive(Default, Clone, Copy)]
pub struct Quick(u64);

impl std::hash::Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..b.len()].copy_from_slice(b);
            self.write_u64(u64::from_le_bytes(word));
        }
    }
    fn write_u8(&mut self, v: u8) {
        self.write_u64(v as u64);
    }
    fn write_u32(&mut self, v: u32) {
        self.write_u64(v as u64);
    }
    fn write_usize(&mut self, v: usize) {
        self.write_u64(v as u64);
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = self.0.wrapping_add(v).wrapping_mul(0xf135_7aea_2e62_a9c5);
    }
}

pub type Map<K, V> = HashMap<K, V, std::hash::BuildHasherDefault<Quick>>;

/// 유니폼 이름과 값. 행렬은 열 우선이다.
pub type Values = HashMap<String, Vec<f64>>;

/// 블록 안의 제자리에 값을 쓴다. 남는 성분은 그대로 0이다.
pub fn write(out: &mut [u8], slot: &Slot, data: &[f64]) {
    let each = (slot.columns * slot.rows) as usize;
    for (i, v) in data.iter().enumerate() {
        let (a, k) = (i / each, i % each);
        if a >= slot.array.0 as usize {
            break;
        }
        let (column, row) = (k / slot.rows as usize, k % slot.rows as usize);
        let at = slot.offset as usize + a * slot.array.1 as usize + column * 16 + row * 4;
        let bytes = match slot.scalar {
            Scalar::Float => (*v as f32).to_le_bytes(),
            Scalar::Int => (*v as i32).to_le_bytes(),
        };
        out[at..at + 4].copy_from_slice(&bytes);
    }
}

/// 물체 묶음의 값. 그릴 때마다 쓰므로 이름을 미리 풀어 둔다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Object {
    Model,
    ModelView,
    Normal,
    Receive,
    Influences,
    BaseInfluence,
    MorphSize,
}

#[derive(Clone)]
pub struct Shader {
    pub objects: Vec<(Object, Slot)>,
    /// 패스 묶음의 자리. 이름은 [`Gpu::names`]의 번호다.
    pub frame: Vec<(u32, Slot)>,
    /// 이 셰이더를 만든 변형과 고친 이름.
    pub variant: (Params, String),
    pub program: glsl::Program,
    label: String,
    /// 무게중심 좌표를 읽는다. 새 판의 Metal 언어가 있어야 한다.
    corners: bool,
    vertex: g::ShaderModule,
    fragment: g::ShaderModule,
    pub groups: [g::BindGroupLayout; 3],
    layout: g::PipelineLayout,
}

impl Shader {
    pub fn new(device: &g::Device, label: &str, program: glsl::Program) -> Self {
        Self::with(device, label, program, |_, make| make())
    }

    /// `share`는 글과 그 글로 모듈을 만드는 일을 받는다. 같은 글의 모듈이 있으면 그것을 돌려준다.
    pub fn with(
        device: &g::Device,
        label: &str,
        mut program: glsl::Program,
        share: impl Fn(&str, &dyn Fn() -> g::ShaderModule) -> g::ShaderModule,
    ) -> Self {
        let make = |source: &str| {
            let descriptor = g::ShaderModuleDescriptor {
                label: Some(label),
                source: g::ShaderSource::Wgsl(source.into()),
            };
            let mut checks = g::ShaderRuntimeChecks::unchecked();
            checks.bounds_checks = true;
            // SAFETY: 소스는 앱에 든 three.js와 장면 코드뿐이고 외부 입력이 섞이지 않는다.
            // 반복문은 모두 상수나 유니폼으로 끝이 정해져 있고 0으로 나누는 정수식이 없다.
            // 배열 경계 검사는 남기고 반복 횟수 검사만 빼 Metal 컴파일과 실행을 줄인다.
            unsafe { device.create_shader_module_trusted(descriptor, checks) }
        };
        let module = |source: &str| share(source, &|| make(source));
        let (vertex, fragment) = (module(&program.vertex), module(&program.fragment));
        let groups = std::array::from_fn(|k| {
            let mut entries = vec![];
            if program.blocks[k].size > 0 {
                entries.push(g::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: g::ShaderStages::VERTEX_FRAGMENT,
                    ty: g::BindingType::Buffer {
                        ty: g::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: None,
                    },
                    count: None,
                });
            }
            for t in program.textures.iter().filter(|t| t.group as usize == k) {
                let shadow = t.dimension == Dimension::Shadow;
                // 32비트 실수 텍스처. iOS의 GPU는 필터링을 지원하지 않을 수 있다.
                // 깊이는 가까운 화소만, 모프 표는 texelFetch로만 읽는다.
                let depth = t.name == "zMap";
                let table = matches!(t.name.as_str(), "morphTargetsTexture" | "morphTexture" | "poseTexture");
                entries.push(g::BindGroupLayoutEntry {
                    binding: t.binding,
                    visibility: g::ShaderStages::VERTEX_FRAGMENT,
                    ty: g::BindingType::Texture {
                        sample_type: if shadow {
                            g::TextureSampleType::Depth
                        } else {
                            g::TextureSampleType::Float { filterable: !(depth || table) }
                        },
                        view_dimension: match t.dimension {
                            Dimension::Cube => g::TextureViewDimension::Cube,
                            Dimension::Array => g::TextureViewDimension::D2Array,
                            _ => g::TextureViewDimension::D2,
                        },
                        multisampled: false,
                    },
                    count: None,
                });
                entries.push(g::BindGroupLayoutEntry {
                    binding: t.binding + 1,
                    visibility: g::ShaderStages::VERTEX_FRAGMENT,
                    ty: g::BindingType::Sampler(if shadow {
                        g::SamplerBindingType::Comparison
                    } else if depth {
                        g::SamplerBindingType::NonFiltering
                    } else {
                        g::SamplerBindingType::Filtering
                    }),
                    count: None,
                });
            }
            device.create_bind_group_layout(&g::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &entries,
            })
        });
        let layout = device.create_pipeline_layout(&g::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(&groups[0]), Some(&groups[1]), Some(&groups[2])],
            immediate_size: 0,
        });
        let objects = program.blocks[2]
            .slots
            .iter()
            .filter_map(|(name, slot)| {
                let kind = match name.as_str() {
                    "modelMatrix" => Object::Model,
                    "modelViewMatrix" => Object::ModelView,
                    "normalMatrix" => Object::Normal,
                    "receiveShadow" => Object::Receive,
                    "morphTargetInfluences" => Object::Influences,
                    "morphTargetBaseInfluence" => Object::BaseInfluence,
                    "morphTargetsTextureSize" => Object::MorphSize,
                    _ => return None,
                };
                Some((kind, slot.clone()))
            })
            .collect();
        // 모듈이 되었으므로 원문은 놓는다. 자리의 표만 쓴다.
        let texts = [&mut program.vertex, &mut program.fragment].map(std::mem::take);
        Self {
            objects,
            frame: vec![],
            variant: Default::default(),
            corners: texts.iter().any(|t| t.contains("@builtin(barycentric)")),
            program,
            label: label.into(),
            vertex,
            fragment,
            groups,
            layout,
        }
    }

    /// 정점 버퍼 자리와 그 자리를 대표하는 속성 이름.
    ///
    /// 간격이 같고 정점별인 속성은 엮은 버퍼 하나를 함께 쓴다.
    pub fn slots<'a>(&'a self, inputs: &'a [Input]) -> impl Iterator<Item = (usize, &'a str, Feed)> {
        let names = self.program.attributes.iter().map(|a| a.name.as_str());
        let owners = places(inputs);
        let mut next = 0;
        names.zip(owners).zip(inputs).filter_map(move |((name, place), input)| {
            (place == next).then(|| {
                next += 1;
                (place, name, input.from)
            })
        })
    }

    pub fn block<V: AsRef<[f64]>>(&self, group: usize, values: &dyn Fn(&str) -> Option<V>) -> Vec<u8> {
        let block = &self.program.blocks[group];
        let mut out = vec![0; block.size as usize];
        for (name, slot) in &block.slots {
            if let Some(data) = values(name) {
                write(&mut out, slot, data.as_ref());
            }
        }
        out
    }

    /// 텍스처 이름마다 뷰와 샘플러를 찾아 바인드 그룹을 만든다.
    pub fn bind<'a>(
        &self,
        device: &g::Device,
        group: usize,
        uniforms: &g::Buffer,
        find: &dyn Fn(&glsl::Texture) -> (&'a g::TextureView, &'a g::Sampler),
    ) -> g::BindGroup {
        let mut entries = vec![];
        let size = self.program.blocks[group].size as u64;
        if size > 0 {
            entries.push(g::BindGroupEntry {
                binding: 0,
                resource: g::BindingResource::Buffer(g::BufferBinding {
                    buffer: uniforms,
                    offset: 0,
                    size: g::BufferSize::new(size),
                }),
            });
        }
        for t in self.program.textures.iter().filter(|t| t.group as usize == group) {
            let (view, sampler) = find(t);
            entries.push(g::BindGroupEntry {
                binding: t.binding,
                resource: g::BindingResource::TextureView(view),
            });
            entries.push(g::BindGroupEntry {
                binding: t.binding + 1,
                resource: g::BindingResource::Sampler(sampler),
            });
        }
        device.create_bind_group(&g::BindGroupDescriptor {
            label: None,
            layout: &self.groups[group],
            entries: &entries,
        })
    }
}

/// 정점 속성 하나의 배치: 형식, 간격, 인스턴스별 여부.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Input {
    /// 열 하나의 형식.
    pub format: g::VertexFormat,
    pub stride: u32,
    pub offset: u32,
    pub instanced: bool,
    pub from: Feed,
}

/// 실수 성분 수에 맞는 정점 형식.
pub const fn floats(components: u32) -> g::VertexFormat {
    match components {
        1 => g::VertexFormat::Float32,
        2 => g::VertexFormat::Float32x2,
        3 => g::VertexFormat::Float32x3,
        _ => g::VertexFormat::Float32x4,
    }
}

/// 속성을 읽을 버퍼.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Feed {
    /// 여러 속성을 엮은 정점 버퍼.
    Vertex,
    /// 행렬과 색을 엮은 인스턴스 버퍼.
    Instance,
    /// 속성 하나만 담은 버퍼.
    Own,
}

/// 속성마다 읽을 버퍼의 자리. 엮은 속성은 첫 속성의 자리를 나눠 쓴다.
fn places(inputs: &[Input]) -> Vec<usize> {
    let mut woven = [None; 2];
    let mut next = 0;
    let mut fresh = || {
        next += 1;
        next - 1
    };
    inputs
        .iter()
        .map(|i| match i.from {
            Feed::Vertex => *woven[0].get_or_insert_with(&mut fresh),
            Feed::Instance => *woven[1].get_or_insert_with(&mut fresh),
            Feed::Own => fresh(),
        })
        .collect()
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct State {
    /// [`Gpu::shaders`]의 번호. 저장하지 않는다.
    #[serde(skip)]
    pub shader: usize,
    pub inputs: Vec<Input>,
    pub topology: g::PrimitiveTopology,
    pub front: g::FrontFace,
    pub cull: Option<g::Face>,
    pub depth: Option<(bool, g::CompareFunction)>,
    /// 폴리곤 오프셋의 (units, factor의 비트).
    pub bias: (i32, u32),
    pub blend: Option<g::BlendState>,
    pub writes: g::ColorWrites,
    pub color: Option<g::TextureFormat>,
    pub samples: u32,
    /// 깊이만 쓰고 버리는 화소가 없으면 조각 셰이더를 뺀다.
    pub fragment: bool,
}

pub const DEPTH: g::TextureFormat = g::TextureFormat::Depth32Float;

/// 또렷한 밉을 읽는 짝([`super::bias`])의 사정.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Twin {
    /// 아직 부탁하지 않았다.
    New,
    Asked,
    /// 읽는 그림이 없거나 만들지 못했다.
    Never,
    /// 짝의 셰이더와 파이프라인.
    Made(usize, usize),
}

pub struct Gpu {
    pub device: g::Device,
    pub queue: g::Queue,
    /// 앱이 화면에 없는 동안 닫힌다.
    pub gate: Arc<super::gate::Gate>,
    pub shaders: Vec<Arc<Shader>>,
    variants: HashMap<(Params, u64), usize>,
    /// 미리 번역한 셰이더. 쓰면 뺀다.
    pub memo: Memo,
    pub warmer: Warmer,
    builder: Option<Builder>,
    broken: std::collections::HashSet<(Params, u64)>,
    /// 패스 유니폼의 이름. 셰이더마다 같은 이름을 문자열로 다시 찾지 않게 번호를 준다.
    pub names: Vec<String>,
    pipelines: Vec<Option<g::RenderPipeline>>,
    states: HashMap<State, usize>,
    /// 파이프라인마다 정점 입력의 배치.
    pub inputs: Vec<Vec<Input>>,
    /// 번호만 정해 두고 아직 만들지 않은 파이프라인.
    pending: Vec<(usize, State)>,
    late: usize,
    /// 파이프라인마다의 짝. 치우침을 쓴 적이 없으면 비어 있다.
    twins: Vec<Twin>,
    maker: Option<Maker>,
    /// 셰이더 번역과 파이프라인 생성에 쓴 시간. 첫 화면을 늦추는 원인을 잰다.
    pub translating: std::time::Duration,
    pub compiling: std::time::Duration,
    pub profiler: Option<Profiler>,
    pub clock: Clock,
    /// 전체 화면 삼각형과 안쪽에서 보는 상자. 위치와 UV를 함께 담는다.
    quad: g::Buffer,
    cube: g::Buffer,
    /// 전체 화면 패스의 유니폼. 값은 거의 바뀌지 않으므로 내용이 같으면 버퍼를 다시 쓴다.
    blocks: HashMap<Vec<u8>, g::Buffer>,
}

/// Metal은 다른 앱을 배려해 동시에 컴파일하는 셰이더 수를 줄인다. 장면을 여는 동안은
/// 사용자가 기다리므로 그 제한을 푼다. 이 속성은 macOS에만 있다.
#[cfg(target_os = "macos")]
fn maximise_compilation(device: &g::Device) {
    use objc2_metal::MTLDevice;
    // SAFETY: 기기를 빌려 속성 하나만 바꾸고 수명이나 명령 큐는 건드리지 않는다.
    if let Some(metal) = unsafe { device.as_hal::<g::hal::api::Metal>() } {
        metal.raw_device().setShouldMaximizeConcurrentCompilation(true);
    }
}

pub enum Shape {
    Quad,
    Cube,
}

pub struct Fill<'a> {
    pub label: &'a str,
    pub shader: usize,
    pub shape: Shape,
    pub values: &'a Values,
    pub textures: &'a [(&'a str, &'a g::TextureView, &'a g::Sampler)],
    pub view: &'a g::TextureView,
    pub format: g::TextureFormat,
}

impl Gpu {
    pub fn new(device: g::Device, queue: g::Queue) -> Self {
        super::msl::limit();
        #[cfg(target_os = "macos")]
        maximise_compilation(&device);
        let vertices = |data: &[[f32; 5]]| {
            device.create_buffer_init(&g::util::BufferInitDescriptor {
                label: Some("fill"),
                contents: bytemuck::cast_slice(data),
                usage: g::BufferUsages::VERTEX,
            })
        };
        let quad = vertices(&[[-1., 3., 0., 0., 2.], [-1., -1., 0., 0., 0.], [3., -1., 0., 2., 0.]]);
        let mut sides = vec![];
        for axis in 0..3 {
            for s in [-2.5f32, 2.5] {
                let corner = |a: f32, b: f32| {
                    let mut p = [0.; 5];
                    p[axis] = s;
                    p[(axis + 1) % 3] = a;
                    p[(axis + 2) % 3] = b;
                    p
                };
                for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., -1.), (1., 1.), (-1., 1.)] {
                    sides.push(corner(a * 2.5, b * 2.5));
                }
            }
        }
        let cube = vertices(&sides);
        let clock = Clock::new(&device, &queue);
        Self {
            device,
            queue,
            gate: Default::default(),
            shaders: vec![],
            variants: HashMap::new(),
            memo: Default::default(),
            warmer: Warmer::default(),
            builder: None,
            broken: Default::default(),
            names: vec![],
            pipelines: vec![],
            states: HashMap::new(),
            inputs: vec![],
            pending: vec![],
            late: 0,
            twins: vec![],
            maker: None,
            translating: Default::default(),
            compiling: Default::default(),
            profiler: None,
            clock,
            quad,
            cube,
            blocks: HashMap::new(),
        }
    }

    pub fn stamp(&mut self, name: &str) -> Option<Stamp> {
        match &mut self.profiler {
            Some(p) => p.stamp(name),
            None => self.clock.stamp(name),
        }
    }

    pub fn pipelines(&self) -> usize {
        self.pipelines.len()
    }

    /// 미리 만들어 두지 않아 그리다가 만든 파이프라인의 수. 주행 중에는 늘지 않아야 한다.
    pub fn late(&self) -> usize {
        self.late
    }

    pub fn cube(&self) -> &g::Buffer {
        &self.cube
    }

    /// `origin`은 원문을 구별하는 값이다. 같은 변형은 한 번만 컴파일한다.
    pub fn shader(&mut self, params: &Params, key: &str, origin: u64, source: &Source) -> Result<usize, String> {
        if !self.has(params, origin) {
            // 미리 만드는 중이면 그것을 기다리는 편이 빠르다.
            self.warmer.fetch(&[(params.clone(), origin)].into());
        }
        if self.has(params, origin) {
            return Ok(self.variants[&(params.clone(), origin)]);
        }
        let start = std::time::Instant::now();
        let ready = self.memo.lock().unwrap().remove(&(params.clone(), origin));
        let program = match ready {
            Some(p) => p,
            None => translate(params, key, origin, source)?,
        };
        let shader = Shader::new(&self.device, &format!("{} {key} {}", params.kind, params.name), program);
        let id = self.adopt(shader, params, key, origin);
        self.translating += start.elapsed();
        Ok(id)
    }

    /// 만든 셰이더에 번호를 준다.
    fn adopt(&mut self, mut shader: Shader, params: &Params, key: &str, origin: u64) -> usize {
        shader.variant = (params.clone(), key.into());
        for (name, slot) in &shader.program.blocks[0].slots {
            let at = self.names.iter().position(|n| n == name).unwrap_or_else(|| {
                self.names.push(name.clone());
                self.names.len() - 1
            });
            shader.frame.push((at as u32, slot.clone()));
        }
        self.shaders.push(Arc::new(shader));
        self.variants.insert((params.clone(), origin), self.shaders.len() - 1);
        self.shaders.len() - 1
    }

    /// 이미 있거나 미리 만들어 둔 셰이더인지. 만들어 둔 것은 파이프라인까지 가져온다. 화질을 바꾸면
    /// 이미 쓰는 셰이더에도 새로 만들어 둔 파이프라인이 있을 수 있다.
    pub fn has(&mut self, params: &Params, origin: u64) -> bool {
        let name = (params.clone(), origin);
        let made = self.warmer.store.lock().unwrap().remove(&name);
        let known = self.variants.get(&name).copied();
        let Some((shader, pipelines)) = made else {
            return known.is_some();
        };
        let shader = known.unwrap_or_else(|| {
            let key = shader.label.clone();
            self.adopt(shader, params, &key, origin)
        });
        for (state, pipeline) in pipelines {
            let state = State { shader, ..state };
            if self.states.contains_key(&state) {
                continue;
            }
            self.inputs.push(state.inputs.clone());
            self.pipelines.push(Some(pipeline));
            self.states.insert(state, self.pipelines.len() - 1);
        }
        true
    }

    /// 셰이더를 뒤에서 만들어 달라고 한다. 이미 부탁했으면 아무 일도 없다.
    pub fn request(&mut self, params: Params, key: &str, origin: u64, source: Source) {
        let (device, gate, memo) = (&self.device, &self.gate, &self.memo);
        let builder = self.builder.get_or_insert_with(|| Builder::new(device.clone(), gate.clone(), memo.clone()));
        builder.shader(params, key, origin, source);
    }

    /// 기다리지 않고 밀린 파이프라인을 뒤로 넘기고, 다 된 것을 받는다.
    pub fn advance(&mut self) {
        let pending = std::mem::take(&mut self.pending);
        if !pending.is_empty() {
            let (device, gate, memo) = (&self.device, &self.gate, &self.memo);
            let builder = self.builder.get_or_insert_with(|| Builder::new(device.clone(), gate.clone(), memo.clone()));
            for (id, state) in pending {
                builder.pipeline(id, self.shaders[state.shader].clone(), state);
            }
        }
        self.receive(false);
    }

    /// 뒤에서 다 된 것을 받는다. `wait`이면 부탁한 것이 모두 올 때까지 기다린다.
    pub fn receive(&mut self, wait: bool) {
        let done = self.builder.as_mut().map_or(vec![], |b| b.collect(wait));
        for made in done {
            match made {
                Made::Shader(params, key, origin, Ok(shader)) => {
                    if !self.has(&params, origin) {
                        self.adopt(*shader, &params, &key, origin);
                    }
                }
                // 실패는 그리는 쪽이 `shader()`에서 다시 만나 알린다.
                Made::Shader(params, _, origin, Err(_)) => drop(self.broken.insert((params, origin))),
                Made::Pipeline(id, pipeline) => self.pipelines[id] = Some(pipeline),
            }
        }
    }

    /// 뒤에서 만드는 것이 남아 있다.
    pub fn busy(&self) -> bool {
        !self.pending.is_empty() || self.builder.as_ref().is_some_and(Builder::busy)
    }

    /// 뒤에서 만들다 실패한 변형.
    pub fn is_broken(&self, params: &Params, origin: u64) -> bool {
        self.broken.contains(&(params.clone(), origin))
    }

    pub fn is_ready(&self, id: usize) -> bool {
        self.pipelines[id].is_some()
    }

    /// 이 파이프라인의 짝을 아직 부탁하지 않았다.
    pub fn lacks_twin(&self, pipeline: usize) -> bool {
        self.twins.get(pipeline).is_none_or(|t| *t == Twin::New)
    }

    /// 다 된 짝의 셰이더와 파이프라인.
    pub fn twin(&self, pipeline: usize) -> Option<(usize, usize)> {
        match self.twins.get(pipeline) {
            Some(Twin::Made(shader, twin)) => Some((*shader, *twin)),
            _ => None,
        }
    }

    /// 부탁한 짝이 남아 있다.
    pub fn makes_twins(&self) -> bool {
        self.maker.as_ref().is_some_and(|m| m.left() > 0)
    }

    /// `shader`로 만든 `pipeline`의 짝을 뒤에서 만들어 달라고 한다. 읽는 그림이 없으면 다시 묻지 않는다.
    pub fn ask_twin(&mut self, pipeline: usize, shader: usize, (params, key, origin, source): (Params, String, u64, Source)) {
        self.twins.resize(self.twins.len().max(pipeline + 1), Twin::New);
        let pictured = self.shaders[shader].program.textures.iter().any(glsl::pictured);
        let state = self.states.iter().find(|(_, id)| **id == pipeline).map(|(state, _)| state.clone());
        let Some(state) = state.filter(|_| pictured) else {
            self.twins[pipeline] = Twin::Never;
            return;
        };
        self.twins[pipeline] = Twin::Asked;
        let maker = self.maker.get_or_insert_with(|| Maker::new(self.device.clone(), self.gate.clone()));
        maker.ask(Ask { plain: pipeline, params: Params { sharp: true, ..params }, key, origin, source, state });
    }

    /// 다 된 짝을 받는다. `wait`이면 부탁한 것이 모두 올 때까지 기다린다.
    pub fn receive_twins(&mut self, wait: bool) {
        let done = self.maker.as_mut().map_or(vec![], |m| m.collect(wait));
        for (ask, made) in done {
            self.twins[ask.plain] = match made {
                Ok((shader, pipeline)) => {
                    let known = self.variants.get(&(ask.params.clone(), ask.origin)).copied();
                    let shader = known.unwrap_or_else(|| self.adopt(shader, &ask.params, &ask.key, ask.origin));
                    self.inputs.push(ask.state.inputs);
                    self.pipelines.push(Some(pipeline));
                    Twin::Made(shader, self.pipelines.len() - 1)
                }
                Err(e) => {
                    eprintln!("또렷한 짝을 만들지 못한 셰이더: {e}");
                    Twin::Never
                }
            };
        }
    }

    /// 치우침이 없는 동안에는 짝을 만들지 않는다. 다 된 것은 다시 켤 때 쓴다.
    pub fn rest_twins(&mut self) {
        if self.maker.is_some() {
            self.receive_twins(false);
            self.maker = None;
            self.twins.iter_mut().filter(|t| **t == Twin::Asked).for_each(|t| *t = Twin::New);
        }
    }

    /// 처음 보는 변형들을 나눠 번역해 둔다. 실패는 [`Self::shader`]가 다시 만나 알린다.
    pub fn translate_all(&mut self, mut list: Vec<(Params, &str, u64, Source)>) {
        let start = std::time::Instant::now();
        list.retain(|v| !self.has(&v.0, v.2));
        if list.is_empty() {
            return;
        }
        self.warmer.fetch(&list.iter().map(|v| (v.0.clone(), v.2)).collect());
        list.retain(|v| !self.has(&v.0, v.2));
        {
            let memo = self.memo.lock().unwrap();
            let mut seen = std::collections::HashSet::new();
            list.retain(|v| {
                let id = (v.0.clone(), v.2);
                !memo.contains_key(&id) && seen.insert(id)
            });
        }
        if list.len() < 2 {
            return;
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(list.len());
        std::thread::scope(|s| {
            for _ in 0..workers {
                s.spawn(|| {
                    while let Some((params, key, origin, source)) = list.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        if let Ok(p) = translate(params, key, *origin, source) {
                            self.memo.lock().unwrap().insert((params.clone(), *origin), p);
                        }
                    }
                });
            }
        });
        self.translating += start.elapsed();
    }

    /// 지금까지 만든 셰이더와 파이프라인 가운데 이름으로 다시 만들 수 있는 것.
    pub fn manifest(&self) -> Vec<Entry> {
        let mut out: Vec<Entry> = vec![];
        // 짝은 켠 뒤에만 만들므로 미리 만들 것에 넣지 않는다.
        for ((params, from), id) in self.variants.iter().filter(|v| !v.0.0.sharp) {
            let key = &self.shaders[*id].variant.1;
            let key = if params.kind == "ShaderMaterial" && !params.name.is_empty() { "" } else { key };
            if seoul_shaders::named(params, key).map(|n| n.0) != Some(*from) {
                continue;
            }
            let states = self.states.keys().filter(|s| s.shader == *id);
            out.push(Entry {
                params: params.clone(),
                key: key.into(),
                states: states.map(|s| State { shader: 0, ..s.clone() }).collect(),
            });
        }
        out
    }

    /// 파이프라인의 번호를 정한다. 쓰기 전에 [`Self::compile`]을 불러야 한다.
    pub fn pipeline(&mut self, state: State) -> usize {
        *self.states.entry(state).or_insert_with_key(|state| {
            self.pipelines.push(None);
            self.inputs.push(state.inputs.clone());
            self.pending.push((self.pipelines.len() - 1, state.clone()));
            self.late += 1;
            self.pipelines.len() - 1
        })
    }

    pub fn ready(&self, id: usize) -> &g::RenderPipeline {
        self.pipelines[id].as_ref().expect("컴파일하지 않은 파이프라인")
    }

    /// 밀린 파이프라인을 나눠 만든다. Metal 컴파일이 첫 화면 시간의 대부분이다.
    pub fn compile(&mut self) {
        let pending = std::mem::take(&mut self.pending);
        if pending.is_empty() {
            return;
        }
        let start = std::time::Instant::now();
        // 같은 셰이더를 쓰는 파이프라인을 동시에 만들면 Metal이 같은 소스를 여러 번
        // 컴파일한다. 셰이더마다 하나를 먼저 만들면 나머지는 그 결과를 다시 쓴다.
        let mut seen = std::collections::HashSet::new();
        let (first, rest): (Vec<_>, Vec<_>) = pending.into_iter().partition(|(_, s)| seen.insert(s.shader));
        self.spread(first);
        self.spread(rest);
        self.compiling += start.elapsed();
    }

    fn spread(&mut self, pending: Vec<(usize, State)>) {
        if pending.is_empty() {
            return;
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(pending.len());
        let (device, gate, shaders, pending, next) = (&self.device, &*self.gate, &self.shaders, &pending, &next);
        let made: Vec<_> = std::thread::scope(|s| {
            let workers: Vec<_> = (0..workers)
                .map(|_| {
                    s.spawn(move || {
                        let mut made = vec![];
                        while let Some((id, state)) = pending.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                            made.push((*id, build(device, gate, &shaders[state.shader], state)));
                        }
                        made
                    })
                })
                .collect();
            workers.into_iter().flat_map(|w| w.join().expect("pipeline compiler")).collect()
        });
        for (id, pipeline) in made {
            self.pipelines[id] = Some(pipeline);
        }
    }

    /// 지금까지의 명령을 제출하고 끝나기를 기다린다. Metal은 명령 버퍼에 담긴 패스마다 저장소를
    /// 잡고 앱이 끝날 때까지 놓지 않는다. 패스 수백 개를 나눠 내면 같은 저장소를 다시 쓴다.
    pub fn turn(&self, encoder: &mut g::CommandEncoder) {
        let next = self.device.create_command_encoder(&Default::default());
        self.gate.submit(&self.queue, std::mem::replace(encoder, next));
        self.device.poll(g::PollType::wait_indefinitely()).unwrap();
    }

    /// 필터와 후처리처럼 한 면을 통째로 채우는 패스.
    pub fn fill(&mut self, encoder: &mut g::CommandEncoder, fill: Fill) {
        let inputs = self.shaders[fill.shader]
            .program
            .attributes
            .iter()
            .map(|a| Input {
                format: floats(if a.name == "uv" { 2 } else { 3 }),
                stride: 20,
                offset: if a.name == "uv" { 12 } else { 0 },
                instanced: false,
                from: Feed::Vertex,
            })
            .collect::<Vec<_>>();
        let pipeline = self.pipeline(State {
            shader: fill.shader,
            inputs,
            topology: g::PrimitiveTopology::TriangleList,
            front: g::FrontFace::Cw,
            cull: None,
            depth: None,
            bias: (0, 0),
            blend: None,
            writes: g::ColorWrites::ALL,
            color: Some(fill.format),
            samples: 1,
            fragment: true,
        });
        // 밀린 다른 것까지 여기서 만들면 주행 중에 화면이 멈춘다.
        let (own, others) = std::mem::take(&mut self.pending).into_iter().partition(|p| p.0 == pipeline);
        self.pending = others;
        self.spread(own);
        let stamp = self.stamp(fill.label);
        if self.blocks.len() > 256 {
            self.blocks.clear();
        }
        let shader = &self.shaders[fill.shader];
        let (device, blocks) = (&self.device, &mut self.blocks);
        let groups: Vec<_> = (0..3)
            .map(|k| {
                let mut data = shader.block(k, &|name| fill.values.get(name));
                data.resize(data.len().max(16), 0);
                let buffer = blocks.entry(data).or_insert_with_key(|data| {
                    device.create_buffer_init(&g::util::BufferInitDescriptor {
                        label: Some("fill"),
                        contents: data,
                        usage: g::BufferUsages::UNIFORM,
                    })
                });
                shader.bind(device, k, buffer, &|t| {
                    let (_, view, sampler) = fill
                        .textures
                        .iter()
                        .find(|(name, ..)| *name == t.name)
                        .unwrap_or_else(|| panic!("{} 텍스처가 없습니다.", t.name));
                    (*view, *sampler)
                })
            })
            .collect();
        let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: Some("fill"),
            color_attachments: &[Some(g::RenderPassColorAttachment {
                view: fill.view,
                depth_slice: None,
                resolve_target: None,
                ops: g::Operations {
                    load: g::LoadOp::Clear(g::Color::TRANSPARENT),
                    store: g::StoreOp::Store,
                },
            })],
            timestamp_writes: stamp.as_ref().map(Stamp::writes),
            ..Default::default()
        });
        pass.set_pipeline(self.ready(pipeline));
        for (k, group) in groups.iter().enumerate() {
            let offsets: &[u32] = if shader.program.blocks[k].size > 0 { &[0] } else { &[] };
            pass.set_bind_group(k as u32, group, offsets);
        }
        let (buffer, count) = match fill.shape {
            Shape::Quad => (&self.quad, 3),
            Shape::Cube => (&self.cube, 36),
        };
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.draw(0..count, 0..1);
    }
}

/// 파이프라인을 만든다. Metal의 컴파일러는 앱 밖의 프로세스라 메모리가 모자라면 멈출 수 있고, 그러면
/// 멀쩡한 셰이더도 실패한다. wgpu는 이 오류를 패닉으로 바꾸므로 여기서 받아 몇 번 더 만들어 본다.
/// 앱이 화면에 없는 동안은 컴파일러도 멈출 수 있어, 만들기 전마다 앱이 돌아오기를 기다린다.
pub fn firm<T>(device: &g::Device, gate: &super::gate::Gate, label: &str, make: impl Fn() -> T) -> T {
    let make = || {
        gate.wait();
        let scope = device.push_error_scope(g::ErrorFilter::Internal);
        let made = make();
        pollster::block_on(scope.pop()).map_or(Ok(made), |e| Err(e.to_string()))
    };
    again(&[50, 200, 800], make).unwrap_or_else(|e| panic!("{label}: {e}"))
}

pub fn build(device: &g::Device, gate: &super::gate::Gate, shader: &Shader, state: &State) -> g::RenderPipeline {
    let make = || pipeline(device, shader, state);
    firm(device, gate, &shader.label, || if shader.corners { make() } else { super::msl::plain(make) })
}

/// 실패하면 `waits`의 밀리초만큼 쉬고 다시 한다. 끝내 안 되면 마지막 오류를 돌려준다.
fn again<T>(waits: &[u64], mut make: impl FnMut() -> Result<T, String>) -> Result<T, String> {
    for ms in waits {
        match make() {
            Ok(made) => return Ok(made),
            Err(e) => eprintln!("파이프라인을 다시 만듭니다: {e}"),
        }
        std::thread::sleep(std::time::Duration::from_millis(*ms));
    }
    make()
}

fn pipeline(device: &g::Device, shader: &Shader, state: &State) -> g::RenderPipeline {
    let mut attributes: Vec<(Input, Vec<g::VertexAttribute>)> = vec![];
    let places = places(&state.inputs);
    for ((a, input), place) in shader.program.attributes.iter().zip(&state.inputs).zip(places) {
        let format = input.format;
        if place == attributes.len() {
            attributes.push((*input, vec![]));
        }
        attributes[place].1.extend((0..a.columns).map(|c| g::VertexAttribute {
            format,
            offset: input.offset as u64 + c as u64 * format.size(),
            shader_location: a.location + c,
        }));
    }
    let buffers: Vec<_> = attributes
        .iter()
        .map(|(input, attributes)| {
            Some(g::VertexBufferLayout {
                array_stride: input.stride as u64,
                step_mode: if input.instanced {
                    g::VertexStepMode::Instance
                } else {
                    g::VertexStepMode::Vertex
                },
                attributes,
            })
        })
        .collect();
    let target = state.color.map(|format| g::ColorTargetState {
        format,
        blend: state.blend,
        write_mask: state.writes,
    });
    device.create_render_pipeline(&g::RenderPipelineDescriptor {
        label: Some("web"),
        layout: Some(&shader.layout),
        vertex: g::VertexState {
            module: &shader.vertex,
            entry_point: Some("main"),
            buffers: &buffers,
            compilation_options: Default::default(),
        },
        primitive: g::PrimitiveState {
            topology: state.topology,
            front_face: state.front,
            cull_mode: state.cull,
            ..Default::default()
        },
        depth_stencil: state.depth.map(|(write, compare)| g::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(write),
            depth_compare: Some(compare),
            stencil: Default::default(),
            bias: g::DepthBiasState {
                constant: state.bias.0,
                slope_scale: f32::from_bits(state.bias.1),
                clamp: 0.,
            },
        }),
        multisample: g::MultisampleState {
            count: state.samples,
            ..Default::default()
        },
        fragment: state.fragment.then(|| g::FragmentState {
            module: &shader.fragment,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            targets: if target.is_some() { std::slice::from_ref(&target) } else { &[] },
        }),
        multiview_mask: None,
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_compilation_is_tried_again() {
        let fails = |n: usize| {
            let mut calls = 0;
            let made = again(&[0, 0], || {
                calls += 1;
                if calls > n { Ok(calls) } else { Err(format!("실패 {calls}")) }
            });
            (made, calls)
        };
        assert_eq!(fails(0), (Ok(1), 1));
        assert_eq!(fails(2), (Ok(3), 3));
        assert_eq!(fails(9), (Err("실패 3".into()), 3));
    }

    #[test]
    fn woven_attributes_share_one_buffer() {
        let input = |from| Input {
            format: floats(3),
            stride: 32,
            offset: 0,
            instanced: false,
            from,
        };
        use Feed::{Instance as I, Own as O, Vertex as V};
        let of = |list: &[Feed]| places(&list.iter().map(|f| input(*f)).collect::<Vec<_>>());
        assert_eq!(of(&[V, O, V, O]), [0, 1, 0, 2]);
        assert_eq!(of(&[I, V, V, I]), [0, 1, 1, 0]);
    }

    #[test]
    fn matrices_and_arrays_use_their_strides() {
        let mut out = vec![0; 96];
        let slot = Slot {
            offset: 0,
            scalar: Scalar::Float,
            columns: 3,
            rows: 3,
            array: (1, 0),
        };
        write(&mut out, &slot, &[1., 2., 3., 4., 5., 6., 7., 8., 9.]);
        let f: &[f32] = bytemuck::cast_slice(&out);
        assert_eq!(&f[..12], [1., 2., 3., 0., 4., 5., 6., 0., 7., 8., 9., 0.]);
        let slot = Slot {
            offset: 48,
            scalar: Scalar::Int,
            columns: 1,
            rows: 2,
            array: (2, 16),
        };
        write(&mut out, &slot, &[1., 2., 3., 4., 99.]);
        let f: &[i32] = bytemuck::cast_slice(&out[48..]);
        assert_eq!(f[..6], [1, 2, 0, 0, 3, 4]);
    }
}
