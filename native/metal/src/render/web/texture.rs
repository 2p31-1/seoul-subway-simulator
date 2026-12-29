//! 이미지 디코드, 텍스처 업로드, 밉맵, 샘플러. WebGL과 같은 형식과 순서를 따른다.
use super::{astc::Packer, gate::Gate, scn};
use std::path::Path;
use wgpu::{self as g, util::DeviceExt};

pub fn from_half(v: u16) -> f32 {
    let sign = if v & 0x8000 != 0 { -1. } else { 1. };
    let (e, m) = ((v >> 10 & 31) as i32, (v & 1023) as f32);
    sign * match e {
        0 => m * 2f32.powi(-24),
        31 => {
            if m == 0. {
                f32::INFINITY
            } else {
                f32::NAN
            }
        }
        _ => (1. + m / 1024.) * 2f32.powi(e - 15),
    }
}

/// three.js `DataUtils.toHalfFloat`처럼 가수를 버림한다.
pub fn to_half(v: f32) -> u16 {
    let bits = v.clamp(-65504., 65504.).to_bits();
    let sign = (bits >> 16 & 0x8000) as u16;
    let e = (bits >> 23 & 255) as i32 - 127;
    let m = bits & 0x7fffff;
    sign | match e {
        ..-24 => 0,
        -24..-14 => ((m | 0x800000) >> (-e - 1)) as u16,
        _ => ((e + 15) as u16) << 10 | (m >> 13) as u16,
    }
}

#[derive(Clone)]
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    /// 참이면 채널마다 f16, 거짓이면 u8인 RGBA.
    pub half: bool,
    pub data: Vec<u8>,
}

fn expand(data: &[f32], channels: usize) -> Vec<u8> {
    data.chunks_exact(channels)
        .flat_map(|p| std::array::from_fn::<f32, 4, _>(|k| p.get(k).copied().unwrap_or((k == 3) as u8 as f32)))
        .flat_map(|v| to_half(v).to_le_bytes())
        .collect()
}

/// `public` 아래의 사진을 푼다.
pub fn open(public: &Path, path: &str) -> Result<Pixels, String> {
    let file = public.join(path);
    let data = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    if path.ends_with(".hdr") {
        let hdr = image::load_from_memory_with_format(&data, image::ImageFormat::Hdr)
            .map_err(|e| format!("{path}: {e}"))?
            .into_rgb32f();
        // three.js는 2^(e-128)/255로, 이 디코더는 2^(e-136)으로 푼다.
        let values: Vec<f32> = hdr.iter().map(|v| v * (256. / 255.)).collect();
        return Ok(Pixels {
            width: hdr.width(),
            height: hdr.height(),
            half: true,
            data: expand(&values, 3),
        });
    }
    let rgba = image::load_from_memory(&data)
        .map_err(|e| format!("{path}: {e}"))?
        .into_rgba8();
    Ok(Pixels {
        width: rgba.width(),
        height: rgba.height(),
        half: false,
        data: rgba.into_raw(),
    })
}

/// 바이트 자료의 성분을 넷으로 늘린다. 없는 성분은 0이고 알파는 1이다.
fn fill(data: &[u8], channels: usize) -> Vec<u8> {
    data.chunks_exact(channels)
        .flat_map(|p| std::array::from_fn::<u8, 4, _>(|k| p.get(k).copied().unwrap_or(if k == 3 { 255 } else { 0 })))
        .collect()
}

/// 이식한 코드가 만든 화소를 GPU에 올릴 RGBA로 바꾼다.
pub fn widen(width: u32, height: u32, channels: usize, scalar: &str, data: &[u8]) -> Pixels {
    let singles = || data.as_chunks().0.iter().map(|b| f32::from_ne_bytes(*b)).collect::<Vec<_>>();
    let data = match (scalar, channels) {
        ("f16", 4) | ("u8", 4) => data.to_vec(),
        ("u8", _) => fill(data, channels),
        _ => expand(&singles(), channels),
    };
    Pixels {
        width,
        height,
        half: scalar != "u8",
        data,
    }
}

/// 이미지 레코드의 화소. 첫 행이 위쪽인 원본 순서 그대로다.
pub fn decode(image: &scn::Image, blob: &[u8], public: &Path) -> Result<Option<Pixels>, String> {
    if let Some(path) = &image.path {
        return open(public, path).map(Some);
    }
    let Some(pixels) = &image.pixels else {
        return Ok(None);
    };
    let channels = match image.format.as_deref() {
        Some("r") => 1,
        Some("rg") => 2,
        _ => 4,
    };
    let (half, data) = match image.scalar.as_deref() {
        Some("f16" | "f32") => (true, expand(&pixels.floats(blob)?, channels)),
        _ if channels == 4 => (false, pixels.bytes(blob)?.to_vec()),
        _ => (false, fill(pixels.bytes(blob)?, channels)),
    };
    Ok(Some(Pixels {
        width: image.width,
        height: image.height,
        half,
        data,
    }))
}

/// 올리는 방법과 읽는 방법. 화소와 별개인 텍스처의 설정이다.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Look {
    pub srgb: bool,
    pub wrap: [g::AddressMode; 2],
    pub mag: g::FilterMode,
    pub min: g::FilterMode,
    /// 축소할 때 밉 사이를 고르는 방법. 없으면 밉을 쓰지 않는다.
    pub mip: Option<g::MipmapFilterMode>,
    pub anisotropy: u16,
    pub flip_y: bool,
    pub mipmaps: bool,
    pub premultiply: bool,
}

impl Look {
    /// 같은 화소에서 같은 GPU 텍스처가 나오는 설정끼리 같은 값.
    pub fn storage(&self) -> [bool; 4] {
        [self.srgb, self.flip_y, self.mipmaps && self.mip.is_some(), self.premultiply]
    }
}

impl Look {
    /// 하늘과 환경맵의 원본인 파노라마.
    pub const PANORAMA: Self = Self {
        srgb: false,
        wrap: [g::AddressMode::ClampToEdge; 2],
        mag: g::FilterMode::Linear,
        min: g::FilterMode::Linear,
        mip: None,
        anisotropy: 1,
        flip_y: true,
        mipmaps: false,
        premultiply: false,
    };
}

impl From<&scn::Texture> for Look {
    fn from(t: &scn::Texture) -> Self {
        let wrap = |s: &String| match s.as_str() {
            "repeat" => g::AddressMode::Repeat,
            "mirror" => g::AddressMode::MirrorRepeat,
            _ => g::AddressMode::ClampToEdge,
        };
        let filter = |s: &str| if s.starts_with("linear") { g::FilterMode::Linear } else { g::FilterMode::Nearest };
        let between = |s: &str| {
            if s.ends_with("mip-linear") { g::MipmapFilterMode::Linear } else { g::MipmapFilterMode::Nearest }
        };
        Self {
            srgb: t.color_space == "srgb",
            wrap: t.wrap.each_ref().map(wrap),
            mag: filter(&t.mag),
            min: filter(&t.min),
            mip: t.min.contains("mip").then(|| between(&t.min)),
            anisotropy: t.anisotropy,
            flip_y: t.flip_y,
            mipmaps: t.mipmaps,
            premultiply: t.premultiply,
        }
    }
}

impl From<&seoul_port::texture::Texture> for Look {
    fn from(t: &seoul_port::texture::Texture) -> Self {
        use seoul_port::texture::{Filter as F, Wrap};
        let smooth = |linear| if linear { g::FilterMode::Linear } else { g::FilterMode::Nearest };
        Self {
            srgb: t.srgb,
            wrap: t.wrap.map(|w| match w {
                Wrap::Clamp => g::AddressMode::ClampToEdge,
                Wrap::Repeat => g::AddressMode::Repeat,
                Wrap::Mirror => g::AddressMode::MirrorRepeat,
            }),
            mag: smooth(t.mag == F::Linear),
            min: smooth(matches!(t.min, F::Linear | F::LinearMipNearest | F::LinearMipLinear)),
            mip: match t.min {
                F::Nearest | F::Linear => None,
                F::NearestMipNearest | F::LinearMipNearest => Some(g::MipmapFilterMode::Nearest),
                F::NearestMipLinear | F::LinearMipLinear => Some(g::MipmapFilterMode::Linear),
            },
            anisotropy: t.anisotropy as u16,
            flip_y: t.flip_y,
            mipmaps: t.mipmaps,
            premultiply: t.premultiply,
        }
    }
}

pub struct Mipper {
    pub gate: std::sync::Arc<Gate>,
    /// 있으면 올린 그림을 압축한다.
    pub packer: Option<Packer>,
    module: g::ShaderModule,
    sampler: g::Sampler,
    pipelines: std::collections::HashMap<g::TextureFormat, g::RenderPipeline>,
    /// 컴퓨트로 줄이는 것. sRGB인지에 따라 다르다.
    shrinkers: [Option<g::ComputePipeline>; 2],
}

/// 앞 단계를 선형으로 줄여 다음 단계에 적는다. 저장하는 텍스처에는 sRGB가 없어 직접 바꿔 적는다.
const SHRINK: &str = "
override SRGB: bool;
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var made: texture_storage_2d<rgba8unorm, write>;
@compute @workgroup_size(8, 8) fn shrink(@builtin(global_invocation_id) id: vec3u) {
    let size = textureDimensions(made);
    if any(id.xy >= size) { return; }
    var c = textureSampleLevel(source, smp, (vec2f(id.xy) + .5) / vec2f(size), 0.);
    if SRGB {
        c = vec4f(select(1.055 * pow(c.rgb, vec3f(1. / 2.4)) - .055, c.rgb * 12.92, c.rgb <= vec3f(.0031308)), c.a);
    }
    textureStore(made, id.xy, c);
}";

impl Mipper {
    pub fn new(device: &g::Device) -> Self {
        Self {
            gate: Default::default(),
            packer: None,
            module: device.create_shader_module(g::ShaderModuleDescriptor {
                label: Some("mip"),
                source: g::ShaderSource::Wgsl(
                    "@group(0) @binding(0) var source: texture_2d<f32>;
                    @group(0) @binding(1) var smp: sampler;
                    struct V { @builtin(position) at: vec4f, @location(0) uv: vec2f };
                    @vertex fn vertex(@builtin(vertex_index) i: u32) -> V {
                        let uv = vec2f(f32(i << 1u & 2u), f32(i & 2u));
                        return V(vec4f(uv.x * 2. - 1., 1. - uv.y * 2., 0., 1.), uv);
                    }
                    @fragment fn reduce(v: V) -> @location(0) vec4f {
                        return textureSampleLevel(source, smp, v.uv, 0.);
                    }"
                    .into(),
                ),
            }),
            sampler: device.create_sampler(&g::SamplerDescriptor {
                mag_filter: g::FilterMode::Linear,
                min_filter: g::FilterMode::Linear,
                ..Default::default()
            }),
            pipelines: Default::default(),
            shrinkers: Default::default(),
        }
    }

    /// 앞 단계를 선형으로 줄인다. sRGB 텍스처는 선형 공간에서 평균한다.
    pub fn generate(&mut self, device: &g::Device, encoder: &mut g::CommandEncoder, texture: &g::Texture) {
        if matches!(texture.format(), g::TextureFormat::Rgba8Unorm | g::TextureFormat::Rgba8UnormSrgb) && texture.depth_or_array_layers() == 1 {
            return self.shrink(device, encoder, texture);
        }
        for layer in 0..texture.depth_or_array_layers() {
            for level in 1..texture.mip_level_count() {
                self.reduce(device, encoder, (texture, level - 1), (texture, level), layer);
            }
        }
    }

    /// 사진의 밉을 컴퓨트로 만든다. 드라이버는 렌더 패스마다 정점을 모을 자리를 따로 잡고 1초쯤 쥐고 있으므로, 역이
    /// 열릴 때 표지 수십 장의 밉을 패스로 만들면 수백 MB가 튄다.
    fn shrink(&mut self, device: &g::Device, encoder: &mut g::CommandEncoder, texture: &g::Texture) {
        let levels = texture.mip_level_count();
        if levels < 2 {
            return;
        }
        let srgb = texture.format().is_srgb();
        let gate = &self.gate;
        let pipeline = self.shrinkers[usize::from(srgb)].get_or_insert_with(|| {
            let module = device.create_shader_module(g::ShaderModuleDescriptor { label: Some("shrink"), source: g::ShaderSource::Wgsl(SHRINK.into()) });
            super::gpu::firm(device, gate, "shrink", || device.create_compute_pipeline(&g::ComputePipelineDescriptor {
                label: Some("shrink"),
                layout: None,
                module: &module,
                entry_point: Some("shrink"),
                compilation_options: g::PipelineCompilationOptions { constants: &[("SRGB", f64::from(u8::from(srgb)))], ..Default::default() },
                cache: None,
            }))
        });
        let size = |level: u32| g::Extent3d { width: (texture.width() >> level).max(1), height: (texture.height() >> level).max(1), depth_or_array_layers: 1 };
        // 2단계부터를 담는다. 원래 텍스처는 컴퓨트가 적을 수 없는 sRGB일 수 있어 끝에 옮긴다.
        let small = device.create_texture(&g::TextureDescriptor {
            label: Some("mips"),
            size: size(1),
            mip_level_count: levels - 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format: g::TextureFormat::Rgba8Unorm,
            usage: g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::STORAGE_BINDING | g::TextureUsages::COPY_SRC,
            view_formats: &[g::TextureFormat::Rgba8UnormSrgb],
        });
        let view = |texture: &g::Texture, level, format, usage| {
            texture.create_view(&g::TextureViewDescriptor { base_mip_level: level, mip_level_count: Some(1), format: Some(format), usage: Some(usage), ..Default::default() })
        };
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(pipeline);
            for level in 1..levels {
                let from = if level == 1 { (texture, 0) } else { (&small, level - 2) };
                let from = view(from.0, from.1, texture.format(), g::TextureUsages::TEXTURE_BINDING);
                let to = view(&small, level - 1, g::TextureFormat::Rgba8Unorm, g::TextureUsages::STORAGE_BINDING);
                let group = device.create_bind_group(&g::BindGroupDescriptor {
                    label: None,
                    layout: &pipeline.get_bind_group_layout(0),
                    entries: &[
                        g::BindGroupEntry { binding: 0, resource: g::BindingResource::TextureView(&from) },
                        g::BindGroupEntry { binding: 1, resource: g::BindingResource::Sampler(&self.sampler) },
                        g::BindGroupEntry { binding: 2, resource: g::BindingResource::TextureView(&to) },
                    ],
                });
                pass.set_bind_group(0, &group, &[]);
                pass.dispatch_workgroups(size(level).width.div_ceil(8), size(level).height.div_ceil(8), 1);
            }
        }
        for level in 1..levels {
            encoder.copy_texture_to_texture(
                g::TexelCopyTextureInfo { mip_level: level - 1, ..small.as_image_copy() },
                g::TexelCopyTextureInfo { mip_level: level, ..texture.as_image_copy() },
                size(level),
            );
        }
    }

    /// 한 단계를 다른 단계에 그린다. 크기가 같으면 그대로 옮긴다.
    pub fn reduce(&mut self, device: &g::Device, encoder: &mut g::CommandEncoder, from: (&g::Texture, u32), to: (&g::Texture, u32), layer: u32) {
        let format = to.0.format();
        let pipeline = self.pipelines.entry(format).or_insert_with(|| {
            super::gpu::firm(device, &self.gate, "mip", || device.create_render_pipeline(&g::RenderPipelineDescriptor {
                label: Some("mip"),
                layout: None,
                vertex: g::VertexState {
                    module: &self.module,
                    entry_point: Some("vertex"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(g::FragmentState {
                    module: &self.module,
                    entry_point: Some("reduce"),
                    compilation_options: Default::default(),
                    targets: &[Some(format.into())],
                }),
                multiview_mask: None,
                cache: None,
            }))
        });
        let view = |(texture, level): (&g::Texture, u32)| {
            texture.create_view(&g::TextureViewDescriptor {
                dimension: Some(g::TextureViewDimension::D2),
                base_mip_level: level,
                mip_level_count: Some(1),
                base_array_layer: layer,
                array_layer_count: Some(1),
                ..Default::default()
            })
        };
        let source = device.create_bind_group(&g::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                g::BindGroupEntry {
                    binding: 0,
                    resource: g::BindingResource::TextureView(&view(from)),
                },
                g::BindGroupEntry {
                    binding: 1,
                    resource: g::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let out = view(to);
        let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: Some("mip"),
            color_attachments: &[Some(g::RenderPassColorAttachment {
                view: &out,
                depth_slice: None,
                resolve_target: None,
                ops: g::Operations {
                    load: g::LoadOp::Clear(g::Color::TRANSPARENT),
                    store: g::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &source, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// 행의 순서와 알파를 설정에 맞춘 화소. 바꿀 것이 없으면 그대로 빌린다.
fn arrange<'a>(data: &'a [u8], stride: usize, half: bool, look: &Look) -> std::borrow::Cow<'a, [u8]> {
    let mut data = std::borrow::Cow::Borrowed(data);
    if look.flip_y {
        let mut turned = Vec::with_capacity(data.len());
        data.chunks_exact(stride).rev().for_each(|row| turned.extend_from_slice(row));
        data = turned.into();
    }
    // 불투명한 그림은 곱해도 값이 같다.
    let clear = || data.chunks_exact(stride.max(4)).any(|row| row.chunks_exact(4).fold(255, |all, p| all & p[3]) < 255);
    if look.premultiply && !half && clear() {
        for p in data.to_mut().chunks_exact_mut(4) {
            let a = p[3] as u32;
            for v in &mut p[..3] {
                *v = ((*v as u32 * a + 127) / 255) as u8;
            }
        }
    }
    data
}

/// 화소를 올리기 전의 빈 텍스처.
pub fn empty(device: &g::Device, (width, height, half): (u32, u32, bool), look: &Look) -> g::Texture {
    let size = g::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let mips = look.mipmaps && look.mip.is_some();
    let format = match (half, look.srgb) {
        (true, _) => g::TextureFormat::Rgba16Float,
        (_, true) => g::TextureFormat::Rgba8UnormSrgb,
        _ => g::TextureFormat::Rgba8Unorm,
    };
    device.create_texture(&g::TextureDescriptor {
        label: Some("web texture"),
        size,
        mip_level_count: if mips {
            size.max_mips(g::TextureDimension::D2)
        } else {
            1
        },
        sample_count: 1,
        dimension: g::TextureDimension::D2,
        format,
        usage: g::TextureUsages::TEXTURE_BINDING
            | g::TextureUsages::COPY_DST
            | g::TextureUsages::RENDER_ATTACHMENT,
        // 압축할 때 저장된 값 그대로 읽는다.
        view_formats: if look.srgb && !half { &[g::TextureFormat::Rgba8Unorm] } else { &[] },
    })
}

/// half 화소의 위아래를 뒤집었을 때의 줄 `from`부터 `count`개.
fn turned(pixels: &Pixels, from: u32, count: u32) -> Vec<u8> {
    let stride = pixels.width as usize * 8;
    let y = (pixels.height - from - count) as usize;
    let mut out = Vec::with_capacity(count as usize * stride);
    let rows = pixels.data[y * stride..][..count as usize * stride].chunks_exact(stride);
    rows.rev().for_each(|row| out.extend_from_slice(row));
    out
}

/// 위아래를 뒤집은 half 텍스처의 줄을 `from`부터 `count`개까지 올리고 올린 수를 돌려준다.
pub fn write_rows(queue: &g::Queue, texture: &g::Texture, pixels: &Pixels, from: u32, count: u32) -> u32 {
    let count = count.min(pixels.height - from);
    let layout = g::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(pixels.width * 8),
        rows_per_image: None,
    };
    let origin = g::Origin3d { x: 0, y: from, z: 0 };
    let size = g::Extent3d {
        width: pixels.width,
        height: count,
        depth_or_array_layers: 1,
    };
    queue.write_texture(g::TexelCopyTextureInfo { origin, ..texture.as_image_copy() }, &turned(pixels, from, count), layout, size);
    count
}

pub fn upload(
    device: &g::Device,
    queue: &g::Queue,
    mipper: &mut Mipper,
    (width, height, half): (u32, u32, bool),
    data: &[u8],
    look: &Look,
) -> g::Texture {
    let stride = width as usize * if half { 8 } else { 4 };
    let data = arrange(data, stride, half, look);
    let size = g::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let mips = look.mipmaps && look.mip.is_some();
    let out = empty(device, (width, height, half), look);
    queue.write_texture(
        out.as_image_copy(),
        &data,
        g::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(stride as u32),
            rows_per_image: None,
        },
        size,
    );
    if mips {
        let mut encoder = device.create_command_encoder(&Default::default());
        mipper.generate(device, &mut encoder, &out);
        mipper.gate.submit(queue, encoder);
    }
    out
}

/// 올리자마자 압축한다. 앱은 `Renderer::pack_next`가 나눠서 한다.
#[cfg(test)]
pub fn upload_packed(
    device: &g::Device,
    queue: &g::Queue,
    mipper: &mut Mipper,
    size: (u32, u32, bool),
    data: &[u8],
    look: &Look,
) -> g::Texture {
    let made = upload(device, queue, mipper, size, data, look);
    match &mipper.packer {
        Some(packer) if made.mip_level_count() > 1 => packer.pack(device, queue, &mipper.gate, made),
        _ => made,
    }
}

/// 압축한 그림을 고쳐 쓸 수 있게 푼다. 밉은 [`replace`]가 다시 만든다. 압축하지 않았으면 없다.
pub fn unpack(device: &g::Device, queue: &g::Queue, mipper: &mut Mipper, texture: &g::Texture, look: &Look) -> Option<g::Texture> {
    if !texture.format().is_compressed() {
        return None;
    }
    let out = empty(device, (texture.width(), texture.height(), false), look);
    let mut encoder = device.create_command_encoder(&Default::default());
    mipper.reduce(device, &mut encoder, (texture, 0), (&out, 0), 0);
    mipper.gate.submit(queue, encoder);
    Some(out)
}

/// 압축해 둔 그림을 밉까지 그대로 올린다.
pub fn upload_baked(device: &g::Device, queue: &g::Queue, b: &seoul_port::texture::Baked, srgb: bool) -> g::Texture {
    let block = match b.block {
        4 => g::AstcBlock::B4x4,
        6 => g::AstcBlock::B6x6,
        n => unreachable!("{n}칸 ASTC"),
    };
    let channel = if srgb { g::AstcChannel::UnormSrgb } else { g::AstcChannel::Unorm };
    let out = device.create_texture(&g::TextureDescriptor {
        label: Some("baked texture"),
        size: g::Extent3d { width: b.width, height: b.height, depth_or_array_layers: 1 },
        mip_level_count: b.levels,
        sample_count: 1,
        dimension: g::TextureDimension::D2,
        format: g::TextureFormat::Astc { block, channel },
        usage: g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let mut data = b.data;
    for (level, [across, down]) in b.sizes().enumerate() {
        let (own, rest) = data.split_at((across * down * 16) as usize);
        data = rest;
        queue.write_texture(
            g::TexelCopyTextureInfo { mip_level: level as u32, ..out.as_image_copy() },
            own,
            g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(across * 16), rows_per_image: None },
            g::Extent3d { width: across * b.block, height: down * b.block, depth_or_array_layers: 1 },
        );
    }
    out
}

/// 올린 RGBA8 텍스처의 일부를 바꾼다. 네모는 원본의 왼쪽 위에서 잰 x, y, 너비, 높이다.
pub fn replace(
    device: &g::Device,
    queue: &g::Queue,
    mipper: &mut Mipper,
    texture: &g::Texture,
    look: &Look,
    [x, y, w, h]: [u32; 4],
    data: &[u8],
) {
    let data = arrange(data, w as usize * 4, false, look);
    let mut to = texture.as_image_copy();
    to.origin = g::Origin3d {
        x,
        y: if look.flip_y { texture.height() - y - h } else { y },
        z: 0,
    };
    let layout = g::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(w * 4),
        rows_per_image: None,
    };
    let size = g::Extent3d {
        width: w,
        height: h,
        depth_or_array_layers: 1,
    };
    queue.write_texture(to, &data, layout, size);
    if texture.mip_level_count() > 1 {
        let mut encoder = device.create_command_encoder(&Default::default());
        mipper.generate(device, &mut encoder, texture);
        mipper.gate.submit(queue, encoder);
    }
}

pub fn sampler(device: &g::Device, t: &Look) -> g::Sampler {
    sharper(device, t, 0.)
}

/// `bias`만큼 치우친 밉을 읽는다. 밉이 없는 그림에는 듣지 않는다.
pub fn sharper(device: &g::Device, t: &Look, bias: f32) -> g::Sampler {
    let linear = g::FilterMode::Linear;
    let smooth = t.mip == Some(g::MipmapFilterMode::Linear) && t.min == linear && t.mag == linear;
    let bias = if t.mip.is_some() { bias } else { 0. };
    super::bias::with(bias, || device.create_sampler(&g::SamplerDescriptor {
        address_mode_u: t.wrap[0],
        address_mode_v: t.wrap[1],
        mag_filter: t.mag,
        min_filter: t.min,
        mipmap_filter: t.mip.unwrap_or(g::MipmapFilterMode::Nearest),
        lod_max_clamp: if t.mip.is_some() { 32. } else { 0. },
        anisotropy_clamp: if smooth { t.anisotropy.clamp(1, 16) } else { 1 },
        ..Default::default()
    }))
}

/// 모프 대상과 가중치처럼 셰이더가 `texelFetch`로만 읽는 실수 자료.
pub fn table(
    device: &g::Device,
    queue: &g::Queue,
    size: [u32; 3],
    format: g::TextureFormat,
    data: &[f32],
) -> g::Texture {
    device.create_texture_with_data(
        queue,
        &g::TextureDescriptor {
            label: Some("web table"),
            size: g::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: size[2],
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format,
            usage: g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST | g::TextureUsages::COPY_SRC,
            view_formats: &[],
        },
        g::util::TextureDataOrder::LayerMajor,
        bytemuck::cast_slice(data),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_floats_round_trip() {
        for v in [0., 1., -2.5, 0.0009765625, 65504., 6.1035156e-5, 2f32.powi(-24)] {
            assert_eq!(from_half(to_half(v)), v, "{v}");
        }
        assert_eq!(to_half(1e-9), 0);
        assert_eq!(from_half(to_half(1e9)), 65504.);
    }

    #[test]
    fn computed_mips_are_what_passes_draw() {
        let adapter = pollster::block_on(g::Instance::default().request_adapter(&Default::default())).unwrap();
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
        let mut mipper = Mipper::new(&device);
        // 홀수로 줄어드는 크기도 본다.
        let (w, h) = (200u32, 84u32);
        let data: Vec<u8> = (0..w * h).flat_map(|k| [(k * 7) as u8, (k / w * 3) as u8, (k % 13 * 19) as u8, 255 - (k % 5 * 40) as u8]).collect();
        for srgb in [false, true] {
            let look = Look { srgb, mipmaps: true, mip: Some(g::MipmapFilterMode::Linear), ..Look::PANORAMA };
            let computed = upload(&device, &queue, &mut mipper, (w, h, false), &data, &look);
            let level = 3;
            let mut found = vec![];
            for drawn in [false, true] {
                let mut encoder = device.create_command_encoder(&Default::default());
                // 앞의 세 단계를 패스로 다시 그려 견준다.
                if drawn {
                    for level in 1..=level {
                        mipper.reduce(&device, &mut encoder, (&computed, level - 1), (&computed, level), 0);
                    }
                }
                let size = g::Extent3d { width: w >> level, height: h >> level, depth_or_array_layers: 1 };
                let plain = device.create_texture(&g::TextureDescriptor {
                    label: None,
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: g::TextureDimension::D2,
                    format: computed.format(),
                    usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC,
                    view_formats: &[],
                });
                mipper.reduce(&device, &mut encoder, (&computed, level), (&plain, 0), 0);
                let read = device.create_buffer(&g::BufferDescriptor { label: None, size: (256 * size.height) as u64, usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ, mapped_at_creation: false });
                let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: None };
                encoder.copy_texture_to_buffer(plain.as_image_copy(), g::TexelCopyBufferInfo { buffer: &read, layout }, size);
                queue.submit([encoder.finish()]);
                read.map_async(g::MapMode::Read, .., |r| r.unwrap());
                device.poll(g::PollType::wait_indefinitely()).unwrap();
                let bytes = read.slice(..).get_mapped_range().unwrap().to_vec();
                found.push(bytes.chunks(256).flat_map(|row| row[..size.width as usize * 4].to_vec()).collect::<Vec<u8>>());
            }
            assert!(found[0].iter().any(|v| *v > 20));
            let worst = found[0].iter().zip(&found[1]).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
            println!("밉 {srgb}: 가장 큰 차이 {worst}");
            assert!(worst <= 2, "{srgb}: {worst}");
        }
    }

    #[test]
    fn rows_sent_apart_are_the_whole_picture() {
        let pixels = Pixels { width: 2, height: 7, half: true, data: (0..2 * 7 * 8).collect() };
        let whole = arrange(&pixels.data, 16, true, &Look::PANORAMA);
        let apart: Vec<u8> = [(0, 3), (3, 3), (6, 1)].iter().flat_map(|(from, n)| turned(&pixels, *from, *n)).collect();
        assert_eq!(apart, *whole);
    }
}
