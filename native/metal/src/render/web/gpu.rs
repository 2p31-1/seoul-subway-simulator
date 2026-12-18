//! 번역한 프로그램을 wgpu 파이프라인과 바인드 그룹으로 묶는다.
use super::{
    glsl::{self, Dimension, Scalar, Slot},
    program::{Params, Source, assemble},
};
use crate::render::skins;
use std::collections::HashMap;
use wgpu::{self as g, util::DeviceExt};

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

pub struct Shader {
    pub program: glsl::Program,
    vertex: g::ShaderModule,
    fragment: g::ShaderModule,
    pub groups: [g::BindGroupLayout; 3],
    layout: g::PipelineLayout,
}

impl Shader {
    fn new(device: &g::Device, label: &str, program: glsl::Program) -> Self {
        let module = |source: &str| {
            device.create_shader_module(g::ShaderModuleDescriptor {
                label: Some(label),
                source: g::ShaderSource::Wgsl(source.into()),
            })
        };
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
                entries.push(g::BindGroupLayoutEntry {
                    binding: t.binding,
                    visibility: g::ShaderStages::VERTEX_FRAGMENT,
                    ty: g::BindingType::Texture {
                        sample_type: if shadow {
                            g::TextureSampleType::Depth
                        } else {
                            g::TextureSampleType::Float { filterable: true }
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
        Self {
            program,
            vertex,
            fragment,
            groups,
            layout,
        }
    }

    pub fn block(&self, group: usize, values: &dyn Fn(&str) -> Option<Vec<f64>>) -> Vec<u8> {
        let block = &self.program.blocks[group];
        let mut out = vec![0; block.size as usize];
        for (name, slot) in &block.slots {
            if let Some(data) = values(name) {
                write(&mut out, slot, &data);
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

/// 정점 속성 하나의 배치: 성분 수, 간격, 인스턴스별 여부.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Input {
    pub components: u32,
    pub stride: u32,
    pub offset: u32,
    pub instanced: bool,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct State {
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

pub struct Gpu {
    pub device: g::Device,
    pub queue: g::Queue,
    pub shaders: Vec<Shader>,
    variants: HashMap<(Params, u64), usize>,
    pub pipelines: Vec<g::RenderPipeline>,
    states: HashMap<State, usize>,
    /// 전체 화면 삼각형과 안쪽에서 보는 상자. 위치와 UV를 함께 담는다.
    quad: g::Buffer,
    cube: g::Buffer,
}

pub enum Shape {
    Quad,
    Cube,
}

pub struct Fill<'a> {
    pub shader: usize,
    pub shape: Shape,
    pub values: &'a Values,
    pub textures: &'a [(&'a str, &'a g::TextureView, &'a g::Sampler)],
    pub view: &'a g::TextureView,
    pub format: g::TextureFormat,
}

impl Gpu {
    pub fn new(device: g::Device, queue: g::Queue) -> Self {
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
        Self {
            device,
            queue,
            shaders: vec![],
            variants: HashMap::new(),
            pipelines: vec![],
            states: HashMap::new(),
            quad,
            cube,
        }
    }

    pub fn cube(&self) -> &g::Buffer {
        &self.cube
    }

    /// `origin`은 원문을 구별하는 값이다. 같은 변형은 한 번만 컴파일한다.
    pub fn shader(&mut self, params: &Params, key: &str, origin: u64, source: &Source) -> Result<usize, String> {
        if let Some(&id) = self.variants.get(&(params.clone(), origin)) {
            return Ok(id);
        }
        let (mut vertex, mut fragment) = assemble(params, source)?;
        if let Some(skin) = skins::find(key) {
            (skin.patch)(&mut vertex, &mut fragment);
        }
        let label = format!("{} {key} {}", params.kind, params.name);
        let program = glsl::translate(&vertex, &fragment).map_err(|e| format!("{label}: {e}"))?;
        self.shaders.push(Shader::new(&self.device, &label, program));
        self.variants.insert((params.clone(), origin), self.shaders.len() - 1);
        Ok(self.shaders.len() - 1)
    }

    pub fn pipeline(&mut self, state: State) -> usize {
        if let Some(&id) = self.states.get(&state) {
            return id;
        }
        let shader = &self.shaders[state.shader];
        let mut attributes: Vec<Vec<g::VertexAttribute>> = vec![];
        for (a, input) in shader.program.attributes.iter().zip(&state.inputs) {
            let format = match input.components {
                1 => g::VertexFormat::Float32,
                2 => g::VertexFormat::Float32x2,
                3 => g::VertexFormat::Float32x3,
                _ => g::VertexFormat::Float32x4,
            };
            attributes.push(
                (0..a.columns)
                    .map(|c| g::VertexAttribute {
                        format,
                        offset: (input.offset + c * 16) as u64,
                        shader_location: a.location + c,
                    })
                    .collect(),
            );
        }
        let buffers: Vec<_> = attributes
            .iter()
            .zip(&state.inputs)
            .map(|(attributes, input)| {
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
        let pipeline = self.device.create_render_pipeline(&g::RenderPipelineDescriptor {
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
        });
        self.pipelines.push(pipeline);
        self.states.insert(state, self.pipelines.len() - 1);
        self.pipelines.len() - 1
    }

    /// 필터와 후처리처럼 한 면을 통째로 채우는 패스.
    pub fn fill(&mut self, encoder: &mut g::CommandEncoder, fill: Fill) {
        let inputs = self.shaders[fill.shader]
            .program
            .attributes
            .iter()
            .map(|a| Input {
                components: if a.name == "uv" { 2 } else { 3 },
                stride: 20,
                offset: if a.name == "uv" { 12 } else { 0 },
                instanced: false,
            })
            .collect::<Vec<_>>();
        let slots = inputs.len() as u32;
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
        let shader = &self.shaders[fill.shader];
        let groups: Vec<_> = (0..3)
            .map(|k| {
                let mut data = shader.block(k, &|name| fill.values.get(name).cloned());
                data.resize(data.len().max(16), 0);
                let buffer = self.device.create_buffer_init(&g::util::BufferInitDescriptor {
                    label: Some("fill"),
                    contents: &data,
                    usage: g::BufferUsages::UNIFORM,
                });
                shader.bind(&self.device, k, &buffer, &|t| {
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
            ..Default::default()
        });
        pass.set_pipeline(&self.pipelines[pipeline]);
        for (k, group) in groups.iter().enumerate() {
            let offsets: &[u32] = if shader.program.blocks[k].size > 0 { &[0] } else { &[] };
            pass.set_bind_group(k as u32, group, offsets);
        }
        let (buffer, count) = match fill.shape {
            Shape::Quad => (&self.quad, 3),
            Shape::Cube => (&self.cube, 36),
        };
        for slot in 0..slots {
            pass.set_vertex_buffer(slot, buffer.slice(..));
        }
        pass.draw(0..count, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
