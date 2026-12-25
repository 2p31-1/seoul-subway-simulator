//! 웹에서 저장한 그리기 호출 하나를 번역한 WGSL로 다시 그려 WebGL 화소와 비교한다.
//!
//! 자료는 `scripts/parity/draws.mjs`가 만든다. 장면 렌더러를 거치지 않으므로
//! 차이가 나면 번역이나 텍스처 필터, 고정 상태의 문제다.
//!
//! `cargo run --release --example draw_replay -- <폴더> [이름에 든 글자]`
//! 결과는 같은 폴더의 `<이름>.png`(웹 | Metal | 차이 8배)와 표준 출력이다.
#[allow(dead_code)]
#[path = "../src/render/web/shaders/glsl.rs"]
mod glsl;
#[allow(dead_code)]
#[path = "../src/render/web/shaders/cars.rs"]
mod cars;
#[allow(dead_code)]
#[path = "../src/render/web/shaders/skins.rs"]
mod skins;
#[allow(dead_code)]
#[path = "../src/render/web/shaders/trains.rs"]
mod trains;

use serde::Deserialize;
use std::{collections::HashMap, path::Path};
use wgpu::{self as g, util::DeviceExt};

#[derive(Deserialize, Clone, Copy)]
struct Part {
    at: usize,
    bytes: usize,
}

#[derive(Deserialize)]
struct Column {
    #[serde(default)]
    divisor: u32,
    data: Option<Part>,
    fixed: Option<[f32; 4]>,
}

#[derive(Deserialize)]
struct Filter {
    wrap: [u32; 2],
    mag: u32,
    min: u32,
    anisotropy: f64,
    compare: u32,
}

#[derive(Deserialize)]
struct Image {
    #[serde(default)]
    file: String,
    kind: String,
    format: String,
    size: [u32; 2],
    levels: Vec<Vec<Part>>,
    sampler: Filter,
}

#[derive(Deserialize)]
struct Fixed {
    depth: bool,
    write: bool,
    compare: u32,
    cull: Option<u32>,
    clockwise: bool,
    offset: Option<[f32; 2]>,
    blend: Option<[u32; 6]>,
    mask: [bool; 4],
}

#[derive(Deserialize)]
struct Draw {
    label: String,
    vertex: String,
    fragment: String,
    mode: u32,
    count: u32,
    first: u32,
    instances: Option<u32>,
    index: Option<Part>,
    attributes: HashMap<String, Vec<Column>>,
    uniforms: HashMap<String, Vec<f64>>,
    textures: HashMap<String, Option<Image>>,
    state: Fixed,
    size: [u32; 2],
    result: Part,
}

fn compare(v: u32) -> g::CompareFunction {
    use g::CompareFunction::*;
    [Never, Less, Equal, LessEqual, Greater, NotEqual, GreaterEqual, Always][(v - 0x200) as usize]
}

fn factor(v: u32) -> g::BlendFactor {
    use g::BlendFactor::*;
    match v {
        0 => Zero,
        1 => One,
        0x300 => Src,
        0x301 => OneMinusSrc,
        0x302 => SrcAlpha,
        0x303 => OneMinusSrcAlpha,
        0x304 => DstAlpha,
        0x305 => OneMinusDstAlpha,
        0x306 => Dst,
        0x307 => OneMinusDst,
        0x308 => SrcAlphaSaturated,
        _ => panic!("혼합 계수 {v:#x}"),
    }
}

fn component(src: u32, dst: u32, op: u32) -> g::BlendComponent {
    use g::BlendOperation::*;
    g::BlendComponent {
        src_factor: factor(src),
        dst_factor: factor(dst),
        operation: match op {
            0x8006 => Add,
            0x8007 => Min,
            0x8008 => Max,
            0x800a => Subtract,
            0x800b => ReverseSubtract,
            _ => panic!("혼합식 {op:#x}"),
        },
    }
}

fn wrap(v: u32) -> g::AddressMode {
    match v {
        0x2901 => g::AddressMode::Repeat,
        0x8370 => g::AddressMode::MirrorRepeat,
        _ => g::AddressMode::ClampToEdge,
    }
}

struct Bench {
    device: g::Device,
    queue: g::Queue,
}

impl Bench {
    fn new() -> Self {
        let instance = g::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("GPU");
        let (device, queue) = pollster::block_on(adapter.request_device(&g::DeviceDescriptor {
            required_features: g::Features::FLOAT32_FILTERABLE,
            required_limits: adapter.limits(),
            ..Default::default()
        }))
        .expect("GPU 장치");
        Self { device, queue }
    }

    fn texture(&self, image: &Image, blob: &[u8]) -> g::TextureView {
        let shadow = image.kind == "shadow";
        let layers = image.levels[0].len() as u32;
        let format = match image.format.as_str() {
            "depth" => g::TextureFormat::Depth32Float,
            "f32" => g::TextureFormat::Rgba32Float,
            "srgb" => g::TextureFormat::Rgba8UnormSrgb,
            _ => g::TextureFormat::Rgba8Unorm,
        };
        let texture = self.device.create_texture(&g::TextureDescriptor {
            label: None,
            size: g::Extent3d { width: image.size[0], height: image.size[1], depth_or_array_layers: layers },
            mip_level_count: image.levels.len() as u32,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format,
            usage: g::TextureUsages::TEXTURE_BINDING
                | if shadow { g::TextureUsages::RENDER_ATTACHMENT } else { g::TextureUsages::COPY_DST },
            view_formats: &[],
        });
        if shadow {
            let part = image.levels[0][0];
            self.depth(&texture, &blob[part.at..][..part.bytes]);
        } else {
            for (level, faces) in image.levels.iter().enumerate() {
                let (w, h) = ((image.size[0] >> level).max(1), (image.size[1] >> level).max(1));
                for (layer, part) in faces.iter().enumerate() {
                    self.queue.write_texture(
                        g::TexelCopyTextureInfo {
                            texture: &texture,
                            mip_level: level as u32,
                            origin: g::Origin3d { x: 0, y: 0, z: layer as u32 },
                            aspect: g::TextureAspect::All,
                        },
                        &blob[part.at..][..part.bytes],
                        g::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(w * if image.format == "f32" { 16 } else { 4 }),
                            rows_per_image: None,
                        },
                        g::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                    );
                }
            }
        }
        texture.create_view(&g::TextureViewDescriptor {
            dimension: Some(match image.kind.as_str() {
                "cube" => g::TextureViewDimension::Cube,
                "array" => g::TextureViewDimension::D2Array,
                _ => g::TextureViewDimension::D2,
            }),
            ..Default::default()
        })
    }

    /// 깊이 텍스처에는 바로 복사할 수 없어 한 번 그려서 채운다.
    fn depth(&self, target: &g::Texture, data: &[u8]) {
        let buffer = self.device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: None,
            contents: data,
            usage: g::BufferUsages::STORAGE,
        });
        let module = self.device.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("depth"),
            source: g::ShaderSource::Wgsl(
                format!(
                    "@group(0) @binding(0) var<storage,read> d:array<f32>;
@vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{{return vec4f(vec2f(f32(i&1u),f32(i>>1u))*4.-1.,0.,1.);}}
@fragment fn fs(@builtin(position) p:vec4f)->@builtin(frag_depth) f32{{return d[u32(p.y)*{}u+u32(p.x)];}}",
                    target.width()
                )
                .into(),
            ),
        });
        let pipeline = self.device.create_render_pipeline(&g::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: g::VertexState { module: &module, entry_point: Some("vs"), buffers: &[], compilation_options: Default::default() },
            primitive: Default::default(),
            depth_stencil: Some(g::DepthStencilState {
                format: g::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(g::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(g::FragmentState { module: &module, entry_point: Some("fs"), targets: &[], compilation_options: Default::default() }),
            multiview_mask: None,
            cache: None,
        });
        let group = self.device.create_bind_group(&g::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[g::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() }],
        });
        let view = target.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                    view: &view,
                    depth_ops: Some(g::Operations { load: g::LoadOp::Clear(1.), store: g::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
    }

    fn sampler(&self, f: &Filter, shadow: bool) -> g::Sampler {
        let linear = |yes| if yes { g::FilterMode::Linear } else { g::FilterMode::Nearest };
        // GL의 최소 필터: 짝수 번호는 최근접, 0x2702부터는 밉 사이를 보간한다.
        let (min, mip) = (f.min & 1 == 1, f.min >= 0x2702);
        let smooth = f.mag == 0x2601 && min && mip;
        self.device.create_sampler(&g::SamplerDescriptor {
            label: None,
            address_mode_u: wrap(f.wrap[0]),
            address_mode_v: wrap(f.wrap[1]),
            mag_filter: linear(f.mag == 0x2601),
            min_filter: linear(min),
            mipmap_filter: if mip { g::MipmapFilterMode::Linear } else { g::MipmapFilterMode::Nearest },
            anisotropy_clamp: if smooth { (f.anisotropy as u16).clamp(1, 16) } else { 1 },
            compare: shadow.then(|| compare(f.compare)),
            ..Default::default()
        })
    }

    fn run(&self, d: &Draw, blob: &[u8], dir: &Path) -> Result<Vec<f32>, String> {
        let key = d.label.split(" | ").next().unwrap_or("");
        let (mut vertex, mut fragment) = (d.vertex.clone(), d.fragment.clone());
        if let Some(skin) = skins::find(key) {
            (skin.patch)(&mut vertex, &mut fragment);
        }
        let program = glsl::translate(&vertex, &fragment)?;
        let device = &self.device;
        let module = |s: &str| {
            device.create_shader_module(g::ShaderModuleDescriptor { label: Some(&d.label), source: g::ShaderSource::Wgsl(s.into()) })
        };
        let (vertex, fragment) = (module(&program.vertex), module(&program.fragment));
        let mut layouts = vec![];
        let mut groups = vec![];
        for k in 0..3 {
            let block = &program.blocks[k];
            let mut entries = vec![];
            let mut views = vec![];
            let mut data = vec![0u8; block.size.max(16) as usize];
            for (name, slot) in &block.slots {
                let Some(values) = d.uniforms.get(name) else {
                    if !name.ends_with("std140_pad") {
                        println!("  웹에 없는 유니폼 {name}");
                    }
                    continue;
                };
                put(&mut data, slot, values);
            }
            if block.size > 0 {
                entries.push(g::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: g::ShaderStages::VERTEX_FRAGMENT,
                    ty: g::BindingType::Buffer { ty: g::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                });
            }
            for t in program.textures.iter().filter(|t| t.group as usize == k) {
                let shadow = t.dimension == glsl::Dimension::Shadow;
                let blank = Image {
                    file: String::new(),
                    kind: match t.dimension {
                        glsl::Dimension::Cube => "cube",
                        glsl::Dimension::Array => "array",
                        glsl::Dimension::Shadow => "shadow",
                        glsl::Dimension::D2 => "2d",
                    }
                    .into(),
                    format: if shadow { "depth" } else { "u8" }.into(),
                    size: [1, 1],
                    levels: vec![vec![Part { at: 0, bytes: 4 }; if t.dimension == glsl::Dimension::Cube { 6 } else { 1 }]],
                    sampler: Filter { wrap: [0x812f; 2], mag: 0x2600, min: 0x2600, anisotropy: 1., compare: 0x203 },
                };
                let saved = d.textures.get(&t.name).and_then(|v| v.as_ref());
                if saved.is_none() {
                    println!("  웹에 없는 텍스처 {}", t.name);
                }
                let pixels = saved.map(|v| std::fs::read(dir.join(&v.file)).unwrap());
                let (image, bytes) = saved.map_or((&blank, &[0u8; 4][..]), |v| (v, pixels.as_deref().unwrap()));
                views.push((t.binding, self.texture(image, bytes), self.sampler(&image.sampler, shadow)));
                entries.push(g::BindGroupLayoutEntry {
                    binding: t.binding,
                    visibility: g::ShaderStages::VERTEX_FRAGMENT,
                    ty: g::BindingType::Texture {
                        sample_type: if shadow { g::TextureSampleType::Depth } else { g::TextureSampleType::Float { filterable: true } },
                        view_dimension: match t.dimension {
                            glsl::Dimension::Cube => g::TextureViewDimension::Cube,
                            glsl::Dimension::Array => g::TextureViewDimension::D2Array,
                            _ => g::TextureViewDimension::D2,
                        },
                        multisampled: false,
                    },
                    count: None,
                });
                entries.push(g::BindGroupLayoutEntry {
                    binding: t.binding + 1,
                    visibility: g::ShaderStages::VERTEX_FRAGMENT,
                    ty: g::BindingType::Sampler(if shadow { g::SamplerBindingType::Comparison } else { g::SamplerBindingType::Filtering }),
                    count: None,
                });
            }
            let layout = device.create_bind_group_layout(&g::BindGroupLayoutDescriptor { label: None, entries: &entries });
            let buffer = device.create_buffer_init(&g::util::BufferInitDescriptor { label: None, contents: &data, usage: g::BufferUsages::UNIFORM });
            let mut bound = vec![];
            if block.size > 0 {
                bound.push(g::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() });
            }
            for (binding, view, sampler) in &views {
                bound.push(g::BindGroupEntry { binding: *binding, resource: g::BindingResource::TextureView(view) });
                bound.push(g::BindGroupEntry { binding: binding + 1, resource: g::BindingResource::Sampler(sampler) });
            }
            groups.push(device.create_bind_group(&g::BindGroupDescriptor { label: None, layout: &layout, entries: &bound }));
            layouts.push(layout);
        }
        let instances = d.instances.unwrap_or(1);
        // 속성의 열마다 버퍼를 하나씩 쓴다. 저장할 때 모두 실수 네 개로 폈다.
        let mut buffers = vec![];
        let mut kinds = vec![];
        for a in &program.attributes {
            let columns = d.attributes.get(&a.name);
            for c in 0..a.columns {
                let column = columns.and_then(|v| v.get(c as usize));
                let (bytes, step) = match column {
                    Some(Column { data: Some(p), divisor, .. }) => {
                        let mode = if *divisor > 0 { g::VertexStepMode::Instance } else { g::VertexStepMode::Vertex };
                        (blob[p.at..][..p.bytes].to_vec(), mode)
                    }
                    other => {
                        let v = other.and_then(|c| c.fixed).unwrap_or([0., 0., 0., 1.]);
                        (bytemuck::cast_slice(&vec![v; instances as usize]).to_vec(), g::VertexStepMode::Instance)
                    }
                };
                buffers.push(device.create_buffer_init(&g::util::BufferInitDescriptor { label: None, contents: &bytes, usage: g::BufferUsages::VERTEX }));
                let format = [g::VertexFormat::Float32, g::VertexFormat::Float32x2, g::VertexFormat::Float32x3, g::VertexFormat::Float32x4][a.components as usize - 1];
                kinds.push((step, [g::VertexAttribute { format, offset: 0, shader_location: a.location + c }]));
            }
        }
        let slots: Vec<_> = kinds
            .iter()
            .map(|(step, a)| Some(g::VertexBufferLayout { array_stride: 16, step_mode: *step, attributes: a }))
            .collect();
        let layouts: Vec<_> = layouts.iter().map(Some).collect();
        let layout = device.create_pipeline_layout(&g::PipelineLayoutDescriptor { label: None, bind_group_layouts: &layouts, immediate_size: 0 });
        let s = &d.state;
        let mut writes = g::ColorWrites::empty();
        for (on, bit) in s.mask.iter().zip([g::ColorWrites::RED, g::ColorWrites::GREEN, g::ColorWrites::BLUE, g::ColorWrites::ALPHA]) {
            writes.set(bit, *on);
        }
        let color = g::TextureFormat::Rgba16Float;
        let pipeline = device.create_render_pipeline(&g::RenderPipelineDescriptor {
            label: Some(&d.label),
            layout: Some(&layout),
            vertex: g::VertexState { module: &vertex, entry_point: Some("main"), buffers: &slots, compilation_options: Default::default() },
            primitive: g::PrimitiveState {
                topology: match d.mode {
                    1 => g::PrimitiveTopology::LineList,
                    3 => g::PrimitiveTopology::LineStrip,
                    4 => g::PrimitiveTopology::TriangleList,
                    5 => g::PrimitiveTopology::TriangleStrip,
                    m => return Err(format!("그리기 방식 {m}")),
                },
                // 화면이 위아래로 뒤집혀 감김 방향도 반대다.
                front_face: if s.clockwise { g::FrontFace::Ccw } else { g::FrontFace::Cw },
                cull_mode: s.cull.map(|c| if c == 0x404 { g::Face::Front } else { g::Face::Back }),
                ..Default::default()
            },
            depth_stencil: Some(g::DepthStencilState {
                format: g::TextureFormat::Depth32Float,
                depth_write_enabled: Some(s.depth && s.write),
                depth_compare: Some(if s.depth { compare(s.compare) } else { g::CompareFunction::Always }),
                stencil: Default::default(),
                bias: s.offset.map_or(Default::default(), |[f, u]| g::DepthBiasState { constant: u as i32, slope_scale: f, clamp: 0. }),
            }),
            multisample: Default::default(),
            fragment: Some(g::FragmentState {
                module: &fragment,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                targets: &[Some(g::ColorTargetState {
                    format: color,
                    blend: s.blend.map(|b| g::BlendState { color: component(b[0], b[1], b[2]), alpha: component(b[3], b[4], b[5]) }),
                    write_mask: writes,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let [w, h] = d.size;
        let target = |format, usage| {
            device.create_texture(&g::TextureDescriptor {
                label: None,
                size: g::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: g::TextureDimension::D2,
                format,
                usage: g::TextureUsages::RENDER_ATTACHMENT | usage,
                view_formats: &[],
            })
        };
        let (image, depth) = (target(color, g::TextureUsages::COPY_SRC), target(g::TextureFormat::Depth32Float, g::TextureUsages::empty()));
        let row = (w * 8).next_multiple_of(256);
        let read = device.create_buffer(&g::BufferDescriptor { label: None, size: (row * h) as u64, usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ, mapped_at_creation: false });
        let index = d.index.map(|p| device.create_buffer_init(&g::util::BufferInitDescriptor { label: None, contents: &blob[p.at..][..p.bytes], usage: g::BufferUsages::INDEX }));
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view: &image.create_view(&Default::default()),
                    depth_slice: None,
                    resolve_target: None,
                    ops: g::Operations { load: g::LoadOp::Clear(g::Color { r: 0.25, g: 0.25, b: 0.25, a: 0. }), store: g::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                    view: &depth.create_view(&Default::default()),
                    depth_ops: Some(g::Operations { load: g::LoadOp::Clear(1.), store: g::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            for (k, group) in groups.iter().enumerate() {
                pass.set_bind_group(k as u32, group, &[]);
            }
            for (k, buffer) in buffers.iter().enumerate() {
                pass.set_vertex_buffer(k as u32, buffer.slice(..));
            }
            if let Some(index) = &index {
                pass.set_index_buffer(index.slice(..), g::IndexFormat::Uint32);
                pass.draw_indexed(0..d.count, 0, 0..instances);
            } else {
                pass.draw(d.first..d.first + d.count, 0..instances);
            }
        }
        encoder.copy_texture_to_buffer(
            image.as_image_copy(),
            g::TexelCopyBufferInfo { buffer: &read, layout: g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } },
            g::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.queue.submit([encoder.finish()]);
        read.slice(..).map_async(g::MapMode::Read, |r| r.unwrap());
        device.poll(g::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let bytes = read.slice(..).get_mapped_range().map_err(|e| e.to_string())?;
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let line = &bytes[(y * row) as usize..][..(w * 8) as usize];
            out.extend(line.chunks_exact(2).map(|b| half(u16::from_le_bytes([b[0], b[1]]))));
        }
        Ok(out)
    }
}

fn half(v: u16) -> f32 {
    let (sign, e, m) = (if v >> 15 == 1 { -1. } else { 1. }, (v >> 10 & 31) as i32, (v & 1023) as f32);
    sign * match e {
        0 => m * 2f32.powi(-24),
        31 if m == 0. => f32::INFINITY,
        31 => f32::NAN,
        _ => (1. + m / 1024.) * 2f32.powi(e - 15),
    }
}

fn put(out: &mut [u8], slot: &glsl::Slot, data: &[f64]) {
    let (each, rows) = ((slot.columns * slot.rows) as usize, slot.rows as usize);
    for (i, v) in data.iter().enumerate() {
        let (a, k) = (i / each, i % each);
        if a >= slot.array.0 as usize {
            break;
        }
        let at = slot.offset as usize + a * slot.array.1 as usize + k / rows * 16 + k % rows * 4;
        let bytes = match slot.scalar {
            glsl::Scalar::Float => (*v as f32).to_le_bytes(),
            glsl::Scalar::Int => (*v as i32).to_le_bytes(),
        };
        out[at..at + 4].copy_from_slice(&bytes);
    }
}

fn srgb(v: f32) -> f32 {
    let v = v.clamp(0., 1.);
    if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1. / 2.4) - 0.055 }
}

/// 웹, Metal, 8배로 키운 차이를 나란히 놓는다. 첫 행이 아래쪽이라 뒤집어 쓴다.
fn sheet(path: &Path, [w, h]: [u32; 2], a: &[f32], b: &[f32]) {
    let mut out = vec![255u8; (w * 3 * h * 3) as usize];
    for y in 0..h as usize {
        for x in 0..w as usize {
            let i = ((h as usize - 1 - y) * w as usize + x) * 4;
            for c in 0..3 {
                let (p, q) = (srgb(a[i + c]), srgb(b[i + c]));
                for (k, v) in [p, q, (p - q).abs() * 8.].into_iter().enumerate() {
                    out[(y * w as usize * 3 + x + k * w as usize) * 3 + c] = (v.min(1.) * 255. + 0.5) as u8;
                }
            }
        }
    }
    image::save_buffer(path, &out, w * 3, h, image::ColorType::Rgb8).unwrap();
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let Some(dir) = args.first() else {
        eprintln!("자료 폴더를 지정하세요.");
        std::process::exit(1);
    };
    let want = args.get(1).map_or("", |s| s.as_str());
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.retain(|p| p.extension().is_some_and(|e| e == "json") && p.to_string_lossy().contains(want));
    files.sort();
    let bench = Bench::new();
    let mut bad = 0;
    for file in files {
        let name = file.file_stem().unwrap().to_string_lossy().into_owned();
        let draw: Draw = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let blob = std::fs::read(file.with_extension("bin")).unwrap();
        let scope = bench.device.push_error_scope(g::ErrorFilter::Validation);
        let made = bench.run(&draw, &blob, Path::new(dir));
        if let Some(e) = pollster::block_on(scope.pop()) {
            println!("오류 {name}: {e}");
            bad += 1;
            continue;
        }
        let made = match made {
            Ok(v) => v,
            Err(e) => {
                println!("오류 {name}: {}", e.lines().take(6).collect::<Vec<_>>().join("\n"));
                bad += 1;
                continue;
            }
        };
        let web: Vec<f32> = bytemuck::pod_collect_to_vec(&blob[draw.result.at..][..draw.result.bytes]);
        let drawn = |p: &[f32]| p[0] != 0.25 || p[1] != 0.25 || p[2] != 0.25 || p[3] != 0.;
        // 차이는 8비트 sRGB 단계로 센다. 한쪽만 그린 화소는 윤곽 차이로 따로 센다.
        let (mut both, mut edge, mut sum, mut over, mut most) = (0u32, 0u32, 0f64, 0u32, 0f32);
        let mut bias = [0f64; 3];
        for (p, q) in web.chunks_exact(4).zip(made.chunks_exact(4)) {
            match (drawn(p), drawn(q)) {
                (true, true) => {
                    let d: [f32; 3] = std::array::from_fn(|c| (srgb(q[c]) - srgb(p[c])) * 255.);
                    let worst = d.iter().fold(0f32, |a, v| if v.is_nan() { 255. } else { a.max(v.abs()) });
                    both += 1;
                    sum += worst as f64;
                    over += (worst > 4.) as u32;
                    most = most.max(worst);
                    for c in 0..3 {
                        bias[c] += d[c] as f64;
                    }
                }
                (false, false) => {}
                _ => edge += 1,
            }
        }
        let n = both.max(1) as f64;
        let ok = over as f64 / n < 0.01 && (edge as f64) < 0.01 * n + 50.;
        bad += !ok as u32;
        println!(
            "{} {name}  화소 {both}  평균 {:.3}  4단계 초과 {:.3}%  최대 {most:.1}  윤곽 {edge}  치우침 {:.2} {:.2} {:.2}",
            if ok { "일치" } else { "차이" },
            sum / n,
            over as f64 / n * 100.,
            bias[0] / n,
            bias[1] / n,
            bias[2] / n
        );
        sheet(&file.with_extension("png"), draw.size, &web, &made);
    }
    std::process::exit((bad > 0) as i32);
}
