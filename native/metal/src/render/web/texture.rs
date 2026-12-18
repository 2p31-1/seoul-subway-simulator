//! 이미지 디코드, 텍스처 업로드, 밉맵, 샘플러. WebGL과 같은 형식과 순서를 따른다.
use super::scn;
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

/// 이미지 레코드의 화소. 첫 행이 위쪽인 원본 순서 그대로다.
pub fn decode(image: &scn::Image, blob: &[u8], public: &Path) -> Result<Option<Pixels>, String> {
    if let Some(path) = &image.path {
        let file = public.join(path);
        let data = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        if path.ends_with(".hdr") {
            let hdr = image::load_from_memory_with_format(&data, image::ImageFormat::Hdr)
                .map_err(|e| format!("{path}: {e}"))?
                .into_rgb32f();
            // three.js는 2^(e-128)/255로, 이 디코더는 2^(e-136)으로 푼다.
            let values: Vec<f32> = hdr.iter().map(|v| v * (256. / 255.)).collect();
            return Ok(Some(Pixels {
                width: hdr.width(),
                height: hdr.height(),
                half: true,
                data: expand(&values, 3),
            }));
        }
        let rgba = image::load_from_memory(&data)
            .map_err(|e| format!("{path}: {e}"))?
            .into_rgba8();
        return Ok(Some(Pixels {
            width: rgba.width(),
            height: rgba.height(),
            half: false,
            data: rgba.into_raw(),
        }));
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
        _ => (
            false,
            pixels
                .bytes(blob)?
                .chunks_exact(channels)
                .flat_map(|p| std::array::from_fn::<u8, 4, _>(|k| p.get(k).copied().unwrap_or(if k == 3 { 255 } else { 0 })))
                .collect(),
        ),
    };
    Ok(Some(Pixels {
        width: image.width,
        height: image.height,
        half,
        data,
    }))
}

pub struct Mipper {
    module: g::ShaderModule,
    sampler: g::Sampler,
    pipelines: std::collections::HashMap<g::TextureFormat, g::RenderPipeline>,
}

impl Mipper {
    pub fn new(device: &g::Device) -> Self {
        Self {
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
        }
    }

    /// 앞 단계를 선형으로 줄인다. sRGB 텍스처는 선형 공간에서 평균한다.
    pub fn generate(&mut self, device: &g::Device, encoder: &mut g::CommandEncoder, texture: &g::Texture) {
        let format = texture.format();
        let pipeline = self.pipelines.entry(format).or_insert_with(|| {
            device.create_render_pipeline(&g::RenderPipelineDescriptor {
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
            })
        });
        for layer in 0..texture.depth_or_array_layers() {
            let view = |level| {
                texture.create_view(&g::TextureViewDescriptor {
                    dimension: Some(g::TextureViewDimension::D2),
                    base_mip_level: level,
                    mip_level_count: Some(1),
                    base_array_layer: layer,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            };
            for level in 1..texture.mip_level_count() {
                let source = device.create_bind_group(&g::BindGroupDescriptor {
                    label: None,
                    layout: &pipeline.get_bind_group_layout(0),
                    entries: &[
                        g::BindGroupEntry {
                            binding: 0,
                            resource: g::BindingResource::TextureView(&view(level - 1)),
                        },
                        g::BindGroupEntry {
                            binding: 1,
                            resource: g::BindingResource::Sampler(&self.sampler),
                        },
                    ],
                });
                let out = view(level);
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
    }
}

pub fn upload(
    device: &g::Device,
    queue: &g::Queue,
    mipper: &mut Mipper,
    pixels: &Pixels,
    texture: &scn::Texture,
) -> g::Texture {
    let stride = pixels.width as usize * if pixels.half { 8 } else { 4 };
    let mut data = pixels.data.clone();
    if texture.premultiply && !pixels.half {
        for p in data.chunks_exact_mut(4) {
            let a = p[3] as u32;
            for v in &mut p[..3] {
                *v = ((*v as u32 * a + 127) / 255) as u8;
            }
        }
    }
    if texture.flip_y {
        data = data.chunks_exact(stride).rev().flatten().copied().collect();
    }
    let size = g::Extent3d {
        width: pixels.width,
        height: pixels.height,
        depth_or_array_layers: 1,
    };
    let mips = texture.mipmaps && texture.min.contains("mip");
    let format = match (pixels.half, texture.color_space.as_str()) {
        (true, _) => g::TextureFormat::Rgba16Float,
        (_, "srgb") => g::TextureFormat::Rgba8UnormSrgb,
        _ => g::TextureFormat::Rgba8Unorm,
    };
    let out = device.create_texture(&g::TextureDescriptor {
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
        view_formats: &[],
    });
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
        queue.submit([encoder.finish()]);
    }
    out
}

pub fn sampler(device: &g::Device, t: &scn::Texture) -> g::Sampler {
    let wrap = |s: &str| match s {
        "repeat" => g::AddressMode::Repeat,
        "mirror" => g::AddressMode::MirrorRepeat,
        _ => g::AddressMode::ClampToEdge,
    };
    let filter = |s: &str| {
        if s.starts_with("linear") {
            g::FilterMode::Linear
        } else {
            g::FilterMode::Nearest
        }
    };
    let mips = t.min.contains("mip");
    let smooth = t.min == "linear-mip-linear" && t.mag == "linear";
    device.create_sampler(&g::SamplerDescriptor {
        address_mode_u: wrap(&t.wrap[0]),
        address_mode_v: wrap(&t.wrap[1]),
        mag_filter: filter(&t.mag),
        min_filter: filter(&t.min),
        mipmap_filter: if t.min.ends_with("mip-linear") {
            g::MipmapFilterMode::Linear
        } else {
            g::MipmapFilterMode::Nearest
        },
        lod_max_clamp: if mips { 32. } else { 0. },
        anisotropy_clamp: if smooth { t.anisotropy.clamp(1, 16) } else { 1 },
        ..Default::default()
    })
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
            usage: g::TextureUsages::TEXTURE_BINDING,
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
}
