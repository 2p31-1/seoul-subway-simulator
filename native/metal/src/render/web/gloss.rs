//! 광택 있는 면에 비치는 주변. 불투명 재질이 알파에 남긴 광택과 깊이만으로, 화면에 보이는
//! 장면에서 비칠 것을 찾는다. 바닥, 유약 타일, 안전문 유리가 같은 길을 거치고 역마다 따로
//! 하는 일은 없다. 화면 밖의 것은 비치지 않으며 그때는 환경맵의 반사가 그대로 남는다.
//!
//! 절반 크기에서 광선을 따라가고, 같은 크기에서 광택에 맞춰 두 방향으로 흐린 뒤 제 크기에 섞는다.
use super::{
    film::HDR,
    gate::Gate,
    gpu::{Gpu, firm},
    mirror::Seen,
    profile::Stamp,
};
use glam::DMat4;
use std::sync::OnceLock;
use wgpu::{self as g, util::DeviceExt};

/// 한 화면의 시점.
#[derive(Clone, Copy)]
pub struct Lens {
    pub view: DMat4,
    pub projection: DMat4,
    pub near: f64,
    pub far: f64,
}

/// 셰이더의 `Lens`. 화소 안에서 밀어 그린 투영이면 민 화소 수도 담아, 셰이더가 깊이의 자리를 바로 읽게 한다.
fn numbers(lens: &Lens, size: [u32; 2]) -> Vec<f32> {
    let (v, p) = (lens.view, lens.projection);
    let eye = v.inverse().w_axis;
    let axis = |k: usize| [v.col(k).x, v.col(k).y, v.col(k).z, 0.];
    // 먼 곳에서도 타일의 자리가 흔들리지 않게 큰 좌표는 덜어 낸다. 타일 너비의 배수여야 한다.
    let home = |v: f64| v.rem_euclid(480.);
    let [w, h] = size.map(f64::from);
    [
        [p.x_axis.x, p.y_axis.y, lens.near, lens.far],
        [w, h, -p.z_axis.x * w / 2., -p.z_axis.y * h / 2.],
        axis(0),
        axis(1),
        axis(2),
        [home(eye.x), eye.y, home(eye.z), 0.],
    ]
    .concat()
    .iter()
    .map(|v| *v as f32)
    .collect()
}

/// 바닥 하나를 거울로 삼아 뒤집어 그린 그림과 그 바닥(`planar.rs`).
pub struct Floor {
    /// 법선과 거기서 눈까지의 높이.
    pub plane: [f64; 4],
    pub image: g::TextureView,
}

pub struct Gloss {
    /// 광선 따라가기, 긴 쪽 흐리기, 짧은 쪽 흐리기, 섞기.
    pipelines: [g::RenderPipeline; 4],
    /// 고른 바닥이 있을 때 광선 따라가기를 대신한다. 처음 쓸 때 만든다.
    planar: OnceLock<[g::RenderPipeline; 1]>,
    /// 앞의 세 패스가 차례로 쓰는 절반 크기의 그림.
    halves: [g::TextureView; 3],
    /// 반사를 더한 장면.
    pub scene: g::TextureView,
    values: g::Buffer,
    linear: g::Sampler,
}

impl Gloss {
    fn pipelines<const N: usize>(device: &g::Device, gate: &Gate, source: &str, names: [&'static str; N]) -> [g::RenderPipeline; N] {
        let module = device.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("gloss"),
            source: g::ShaderSource::Wgsl(source.into()),
        });
        let pipeline = |name: &'static str| {
            firm(device, gate, name, || {
                device.create_render_pipeline(&g::RenderPipelineDescriptor {
                    label: Some(name),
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
                        entry_point: Some(name),
                        compilation_options: Default::default(),
                        targets: &[Some(HDR.into())],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
            })
        };
        names.map(pipeline)
    }

    /// `old`는 크기가 바뀌기 전의 것이다. 파이프라인을 다시 써 화면이 멈추지 않게 한다.
    pub fn new(device: &g::Device, gate: &Gate, size: [u32; 2], old: Option<&Self>) -> Self {
        let pipelines = old.map_or_else(
            || Self::pipelines(device, gate, seoul_shaders::GLOSS, ["trace", "soften", "widen", "blend"]),
            |o| o.pipelines.clone(),
        );
        let target = |[width, height]: [u32; 2]| {
            let texture = device.create_texture(&g::TextureDescriptor {
                label: Some("gloss"),
                size: g::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: g::TextureDimension::D2,
                format: HDR,
                // 시험에서만 되읽는다.
                usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING | if cfg!(test) { g::TextureUsages::COPY_SRC } else { g::TextureUsages::empty() },
                view_formats: &[],
            });
            texture.create_view(&Default::default())
        };
        Self {
            pipelines,
            planar: old.map(|o| o.planar.clone()).unwrap_or_default(),
            halves: [(); 3].map(|()| target(size.map(|v| v.div_ceil(2)))),
            scene: target(size),
            values: device.create_buffer(&g::BufferDescriptor {
                label: Some("gloss"),
                size: 96,
                usage: g::BufferUsages::UNIFORM | g::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            linear: device.create_sampler(&g::SamplerDescriptor {
                mag_filter: g::FilterMode::Linear,
                min_filter: g::FilterMode::Linear,
                ..Default::default()
            }),
        }
    }

    /// `scene`에 비친 것을 더해 [`Self::scene`]에 남긴다. `depth`는 표본을 하나로 줄인 깊이다.
    /// 고른 바닥이 있으면 거기서는 그 그림을 읽는다. `seen`은 광선으로도 찾을 때만 있다.
    /// `lens`의 투영은 그 깊이를 그린 것이어야 한다. 화소 안에서 밀어 그렸으면 밀린 투영이다.
    pub fn draw(&self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, scene: &g::TextureView, depth: &g::TextureView, size: [u32; 2], (lens, floor, seen): (&Lens, Option<&Floor>, Option<&Seen>)) {
        // 이 값은 프레임마다 한 번만 쓰고, 명령 버퍼는 그 뒤에 보낸다.
        let staged = gpu.device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("gloss"),
            contents: bytemuck::cast_slice(&numbers(lens, size)),
            usage: g::BufferUsages::COPY_SRC,
        });
        encoder.copy_buffer_to_buffer(&staged, 0, &self.values, 0, 96);
        let floor = floor.map(|f| {
            let pipeline = &self.planar.get_or_init(|| Self::pipelines(&gpu.device, &gpu.gate, &seoul_shaders::planar(), ["planar"]))[0];
            let plane = gpu.device.create_buffer_init(&g::util::BufferInitDescriptor {
                label: Some("planar"),
                contents: bytemuck::cast_slice(&f.plane.map(|v| v as f32)),
                usage: g::BufferUsages::UNIFORM,
            });
            (pipeline, plane, &f.image)
        });
        // 패스마다 앞 패스의 그림을 읽는다.
        let [hits, soft, wide] = &self.halves;
        let steps = [(hits, None), (soft, Some(hits)), (wide, Some(soft)), (&self.scene, Some(wide))];
        for (k, (pipeline, (view, before))) in self.pipelines.iter().zip(steps).enumerate() {
            let mut entries = vec![
                g::BindGroupEntry { binding: 0, resource: self.values.as_entire_binding() },
                g::BindGroupEntry { binding: 1, resource: g::BindingResource::TextureView(scene) },
                g::BindGroupEntry { binding: 2, resource: g::BindingResource::TextureView(depth) },
                g::BindGroupEntry { binding: 3, resource: g::BindingResource::Sampler(&self.linear) },
            ];
            let mut pipeline = pipeline;
            if let Some(before) = before {
                entries.push(g::BindGroupEntry { binding: 4, resource: g::BindingResource::TextureView(before) });
            } else if let Some((planar, plane, image)) = &floor {
                pipeline = planar;
                entries.push(g::BindGroupEntry { binding: 5, resource: plane.as_entire_binding() });
                entries.push(g::BindGroupEntry { binding: 6, resource: g::BindingResource::TextureView(image) });
            }
            if let Some(seen) = seen {
                pipeline = seen.step(k, floor.is_some());
                entries.extend(seen.entries(k));
            }
            let group = gpu.device.create_bind_group(&g::BindGroupDescriptor {
                label: Some("gloss"),
                layout: &pipeline.get_bind_group_layout(0),
                entries: &entries,
            });
            let stamp = gpu.stamp("광택");
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("gloss"),
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: g::Operations { load: g::LoadOp::Clear(g::Color::TRANSPARENT), store: g::StoreOp::Store },
                })],
                timestamp_writes: stamp.as_ref().map(Stamp::writes),
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

#[cfg(test)]
#[path = "gloss_tests.rs"]
mod tests;
