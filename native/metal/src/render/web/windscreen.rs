//! 앞유리의 빗방울과 눈. 어디가 얼마나 젖었는지는 장면이 셈하고(`scene::windscreen`), 여기서는 그
//! 지도와 유리의 모양으로 방울을 그린다. 방울에 비칠 그림은 이미 그린 화면을 줄여 쓴다.
//! 유리가 마르면 부르지 않으므로 맑은 날의 화면은 달라지지 않는다.
use super::{
    film::HDR,
    gate::Gate,
    gloss::Lens,
    gpu::{Gpu, firm},
    profile::Stamp,
};
use glam::DMat4;
use seoul_port::scene::windscreen::{Drops, Pane};
use std::sync::Arc;
use wgpu::{self as g, util::DeviceExt};

/// 방울에 비칠 그림은 화면의 이만큼이다. 셰이더의 `soften`도 같은 수를 쓴다.
const SMALL: u32 = 6;
const NUMBERS: usize = 32;

/// 유리 하나의 모양과 젖은 지도.
struct Sheet {
    pane: Arc<Pane>,
    mesh: g::Buffer,
    corners: u32,
    water: g::Texture,
}

pub struct Windscreen {
    soften: g::RenderPipeline,
    drops: g::RenderPipeline,
    linear: g::Sampler,
    values: g::Buffer,
    small: Option<(g::TextureView, [u32; 2])>,
    sheet: Option<Sheet>,
}

impl Windscreen {
    pub fn new(device: &g::Device, gate: &Gate) -> Self {
        let module = device.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("windscreen"),
            source: g::ShaderSource::Wgsl(seoul_shaders::WINDSCREEN.into()),
        });
        let place = g::VertexBufferLayout {
            array_stride: 12,
            step_mode: g::VertexStepMode::Vertex,
            attributes: &g::vertex_attr_array![0 => Float32x3],
        };
        let pipeline = |vertex: &'static str, fragment: &'static str, buffers: &[Option<g::VertexBufferLayout>], blend| {
            firm(device, gate, fragment, || {
                device.create_render_pipeline(&g::RenderPipelineDescriptor {
                    label: Some(fragment),
                    layout: None,
                    vertex: g::VertexState { module: &module, entry_point: Some(vertex), buffers, compilation_options: Default::default() },
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(g::FragmentState {
                        module: &module,
                        entry_point: Some(fragment),
                        compilation_options: Default::default(),
                        targets: &[Some(g::ColorTargetState { format: HDR, blend, write_mask: g::ColorWrites::ALL })],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
            })
        };
        Self {
            soften: pipeline("whole", "soften", &[], None),
            drops: pipeline("pane", "drops", &[Some(place)], Some(g::BlendState::PREMULTIPLIED_ALPHA_BLENDING)),
            linear: device.create_sampler(&g::SamplerDescriptor {
                mag_filter: g::FilterMode::Linear,
                min_filter: g::FilterMode::Linear,
                ..Default::default()
            }),
            values: device.create_buffer(&g::BufferDescriptor {
                label: Some("windscreen"),
                size: (NUMBERS * 4) as u64,
                usage: g::BufferUsages::UNIFORM | g::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            small: None,
            sheet: None,
        }
    }

    fn prepare(&mut self, gpu: &Gpu, size: [u32; 2], pane: &Arc<Pane>) {
        let texture = |label, [width, height]: [u32; 2], format, usage| {
            gpu.device.create_texture(&g::TextureDescriptor {
                label: Some(label),
                size: g::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: g::TextureDimension::D2,
                format,
                usage: usage | g::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        };
        let small = size.map(|v| v.div_ceil(SMALL).max(1));
        if self.small.as_ref().is_none_or(|(_, old)| *old != small) {
            let view = texture("windscreen", small, HDR, g::TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default());
            self.small = Some((view, small));
        }
        if self.sheet.as_ref().is_none_or(|old| !Arc::ptr_eq(&old.pane, pane)) {
            self.sheet = Some(Sheet {
                pane: pane.clone(),
                mesh: gpu.device.create_buffer_init(&g::util::BufferInitDescriptor {
                    label: Some("windscreen"),
                    contents: bytemuck::cast_slice(&pane.mesh),
                    usage: g::BufferUsages::VERTEX,
                }),
                corners: pane.mesh.len() as u32,
                water: texture("windscreen water", pane.size.map(|v| v as u32), g::TextureFormat::Rgba8Unorm, g::TextureUsages::COPY_DST),
            });
        }
    }

    /// `scene` 위에 방울을 얹는다. `size`는 그 크기이고, `depth`는 표본을 하나로 줄인 깊이로 더 작아도 된다.
    #[expect(clippy::too_many_arguments)]
    pub fn draw(
        &mut self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, scene: &g::TextureView, depth: &g::TextureView, size: [u32; 2], lens: &Lens, glass: &Drops,
    ) {
        self.prepare(gpu, size, &glass.pane);
        let (Some((small, _)), Some(sheet)) = (&self.small, &self.sheet) else { return };
        let extent = sheet.water.size();
        let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(extent.width * 4), rows_per_image: None };
        gpu.queue.write_texture(sheet.water.as_image_copy(), bytemuck::cast_slice(&glass.map), layout, extent);

        let place = lens.projection * lens.view * DMat4::from_cols_array(&glass.car.elements);
        let pane = &*glass.pane;
        let wide = pane.metres();
        let [a, b] = glass.pivots;
        let numbers: Vec<f32> = place
            .to_cols_array()
            .into_iter()
            .chain([lens.near, lens.far, f64::from(size[0]), f64::from(size[1])])
            .chain([pane.origin[0], pane.origin[1], wide[0], wide[1]])
            .chain([glass.run[0], glass.run[1], glass.way, glass.wind])
            .chain([a[0], a[1], b[0], b[1]])
            .map(|v| v as f32)
            .collect();
        debug_assert_eq!(numbers.len(), NUMBERS);
        let staged = gpu.device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("windscreen"),
            contents: bytemuck::cast_slice(&numbers),
            usage: g::BufferUsages::COPY_SRC,
        });
        encoder.copy_buffer_to_buffer(&staged, 0, &self.values, 0, (NUMBERS * 4) as u64);

        let water = sheet.water.create_view(&Default::default());
        let picture = |image| {
            [
                g::BindGroupEntry { binding: 1, resource: g::BindingResource::TextureView(image) },
                g::BindGroupEntry { binding: 2, resource: g::BindingResource::Sampler(&self.linear) },
            ]
        };
        let rest = [
            g::BindGroupEntry { binding: 0, resource: self.values.as_entire_binding() },
            g::BindGroupEntry { binding: 3, resource: g::BindingResource::TextureView(depth) },
            g::BindGroupEntry { binding: 4, resource: g::BindingResource::TextureView(&water) },
        ];
        let passes = [
            (&self.soften, small, picture(scene).to_vec(), g::LoadOp::Clear(g::Color::BLACK)),
            (&self.drops, scene, picture(small).into_iter().chain(rest).collect(), g::LoadOp::Load),
        ];
        for (k, (pipeline, view, entries, load)) in passes.into_iter().enumerate() {
            let group = gpu.device.create_bind_group(&g::BindGroupDescriptor {
                label: Some("windscreen"),
                layout: &pipeline.get_bind_group_layout(0),
                entries: &entries,
            });
            let stamp = gpu.stamp("앞유리");
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("windscreen"),
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: g::Operations { load, store: g::StoreOp::Store },
                })],
                timestamp_writes: stamp.as_ref().map(Stamp::writes),
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            if k == 0 {
                pass.draw(0..3, 0..1);
            } else {
                pass.set_vertex_buffer(0, sheet.mesh.slice(..));
                pass.draw(0..sheet.corners, 0..1);
            }
        }
    }
}
