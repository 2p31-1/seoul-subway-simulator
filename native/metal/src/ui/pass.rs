//! The last pass of a frame: scene, frosted panels, interface.
use super::{paint::Glass, view::Patch};
use wgpu as g;

const PLAIN: g::TextureFormat = g::TextureFormat::Rgba8Unorm;

struct Sized {
    size: (u32, u32),
    /// The finished scene, linear values in an sRGB format.
    scene: g::Texture,
    mix: g::TextureView,
    page: g::Texture,
    page_view: g::TextureView,
    quarter: g::TextureView,
}
pub struct Pass {
    capture: g::RenderPipeline,
    reduce: g::RenderPipeline,
    smear: g::RenderPipeline,
    frost: g::RenderPipeline,
    compose: g::RenderPipeline,
    layout: g::BindGroupLayout,
    sampler: g::Sampler,
    blank: g::TextureView,
    format: g::TextureFormat,
    sized: Option<Sized>,
    glass: Vec<Glass>,
    /// The page texture has no complete picture yet.
    stale: bool,
}

fn texture(device: &g::Device, label: &str, (w, h): (u32, u32), format: g::TextureFormat, usage: g::TextureUsages) -> g::Texture {
    device.create_texture(&g::TextureDescriptor {
        label: Some(label),
        size: g::Extent3d {
            width: w.max(1),
            height: h.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: g::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

impl Pass {
    pub fn new(device: &g::Device, format: g::TextureFormat) -> Self {
        let module = device.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("Interface"),
            source: g::ShaderSource::Wgsl(include_str!("glass.wgsl").into()),
        });
        let picture = |binding| g::BindGroupLayoutEntry {
            binding,
            visibility: g::ShaderStages::FRAGMENT,
            ty: g::BindingType::Texture {
                sample_type: g::TextureSampleType::Float { filterable: true },
                view_dimension: g::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&g::BindGroupLayoutDescriptor {
            label: Some("Interface"),
            entries: &[
                picture(0),
                g::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: g::ShaderStages::FRAGMENT,
                    ty: g::BindingType::Sampler(g::SamplerBindingType::Filtering),
                    count: None,
                },
                g::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: g::ShaderStages::VERTEX_FRAGMENT,
                    ty: g::BindingType::Buffer {
                        ty: g::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                picture(3),
            ],
        });
        let shared = device.create_pipeline_layout(&g::PipelineLayoutDescriptor {
            label: Some("Interface"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipeline = |vertex: &str, fragment: &str, format, blend| {
            device.create_render_pipeline(&g::RenderPipelineDescriptor {
                label: Some(fragment),
                layout: Some(&shared),
                vertex: g::VertexState {
                    module: &module,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: g::PrimitiveState {
                    topology: if vertex == "quad" {
                        g::PrimitiveTopology::TriangleStrip
                    } else {
                        g::PrimitiveTopology::TriangleList
                    },
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(g::FragmentState {
                    module: &module,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(g::ColorTargetState {
                        format,
                        blend,
                        write_mask: g::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let blank = texture(device, "No interface", (1, 1), PLAIN, g::TextureUsages::TEXTURE_BINDING);
        Self {
            capture: pipeline("screen", "capture", PLAIN, None),
            reduce: pipeline("screen", "reduce", PLAIN, None),
            smear: pipeline("screen", "smear", PLAIN, None),
            frost: pipeline("quad", "frost", PLAIN, Some(g::BlendState::ALPHA_BLENDING)),
            compose: pipeline("screen", "compose", format, None),
            layout,
            sampler: device.create_sampler(&g::SamplerDescriptor {
                mag_filter: g::FilterMode::Linear,
                min_filter: g::FilterMode::Linear,
                ..Default::default()
            }),
            blank: blank.create_view(&Default::default()),
            format,
            sized: None,
            glass: Vec::new(),
            stale: true,
        }
    }

    /// Where the scene is drawn instead of the window.
    pub fn scene(&mut self, device: &g::Device, size: (u32, u32)) -> g::TextureView {
        if self.sized.as_ref().is_none_or(|s| s.size != size) {
            let drawn = g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::RENDER_ATTACHMENT;
            let view = |label, size| texture(device, label, size, PLAIN, drawn).create_view(&Default::default());
            let page = texture(device, "Interface", size, PLAIN, g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST);
            self.sized = Some(Sized {
                size,
                scene: texture(device, "Scene", size, self.format, drawn),
                mix: view("Scene and panels", size),
                page_view: page.create_view(&Default::default()),
                page,
                quarter: view("Quarter scene", (size.0.div_ceil(4), size.1.div_ceil(4))),
            });
            self.stale = true;
            self.glass.clear();
        }
        self.sized.as_ref().unwrap().scene.create_view(&Default::default())
    }

    fn bind(&self, device: &g::Device, source: &g::TextureView, page: &g::TextureView, data: [f32; 12]) -> g::BindGroup {
        use g::util::DeviceExt;
        let uniform = device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("Interface step"),
            contents: bytemuck::cast_slice(&data),
            usage: g::BufferUsages::UNIFORM,
        });
        device.create_bind_group(&g::BindGroupDescriptor {
            label: Some("Interface step"),
            layout: &self.layout,
            entries: &[
                g::BindGroupEntry {
                    binding: 0,
                    resource: g::BindingResource::TextureView(source),
                },
                g::BindGroupEntry {
                    binding: 1,
                    resource: g::BindingResource::Sampler(&self.sampler),
                },
                g::BindGroupEntry {
                    binding: 2,
                    resource: uniform.as_entire_binding(),
                },
                g::BindGroupEntry {
                    binding: 3,
                    resource: g::BindingResource::TextureView(page),
                },
            ],
        })
    }

    /// Ask the page for `View::repaint` and a full patch.
    pub fn needs_full(&self) -> bool {
        self.stale
    }
    /// Take over a change of the interface. Patches of another size, left
    /// over from before a resize, are ignored.
    pub fn apply(&mut self, queue: &g::Queue, patch: &Patch) {
        let Some(s) = self.sized.as_ref().filter(|s| s.size == patch.size) else {
            return;
        };
        if self.stale && !patch.full() {
            return;
        }
        self.stale = false;
        self.glass.clone_from(&patch.glass);
        let [x0, y0, x1, y1] = patch.rect;
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        queue.write_texture(
            g::TexelCopyTextureInfo {
                texture: &s.page,
                mip_level: 0,
                origin: g::Origin3d { x: x0 as u32, y: y0 as u32, z: 0 },
                aspect: g::TextureAspect::All,
            },
            &patch.pixels,
            g::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some((x1 - x0) as u32 * 4),
                rows_per_image: None,
            },
            g::Extent3d {
                width: (x1 - x0) as u32,
                height: (y1 - y0) as u32,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Draw the scene and the interface applied last into `target`.
    pub fn draw(&self, device: &g::Device, encoder: &mut g::CommandEncoder, target: &g::TextureView) {
        let s = self.sized.as_ref().expect("scene() comes first");
        let glass = &self.glass;
        let size = [s.size.0 as f32, s.size.1 as f32];
        let mut step = |label: &str, view: &g::TextureView, clear: bool, pipeline: &g::RenderPipeline, groups: &[g::BindGroup], vertices: u32| {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: g::Operations {
                        load: if clear { g::LoadOp::Clear(g::Color::BLACK) } else { g::LoadOp::Load },
                        store: g::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            for group in groups {
                pass.set_bind_group(0, group, &[]);
                pass.draw(0..vertices, 0..1);
            }
        };
        let none = [0.; 12];
        let scene = s.scene.create_view(&Default::default());
        step("Scene values", &s.mix, true, &self.capture, &[self.bind(device, &scene, &self.blank, none)], 3);
        if !glass.is_empty() {
            let small = (s.size.0.div_ceil(4), s.size.1.div_ceil(4));
            let drawn = g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::RENDER_ATTACHMENT;
            step("Quarter", &s.quarter, true, &self.reduce, &[self.bind(device, &s.mix, &self.blank, none)], 3);
            let mut soft: Vec<(f32, g::TextureView)> = Vec::new();
            for p in glass {
                if soft.iter().any(|b| b.0 == p.sigma) {
                    continue;
                }
                let mut from = s.quarter.clone();
                for direction in [[1., 0.], [0., 1.]] {
                    let view = texture(device, "Blur", small, PLAIN, drawn).create_view(&Default::default());
                    let mut data = none;
                    data[8..11].copy_from_slice(&[direction[0], direction[1], (p.sigma / 4.).max(0.3)]);
                    step("Blur", &view, true, &self.smear, &[self.bind(device, &from, &self.blank, data)], 3);
                    from = view;
                }
                soft.push((p.sigma, from));
            }
            let groups: Vec<g::BindGroup> = glass
                .iter()
                .map(|p: &Glass| {
                    let [x, y, w, h] = p.rect;
                    let data = [x, y, w, h, p.radius, p.opacity, size[0], size[1], 0., 0., 0., 0.];
                    let blurred = &soft.iter().find(|b| b.0 == p.sigma).unwrap().1;
                    self.bind(device, blurred, &self.blank, data)
                })
                .collect();
            step("Frosted panels", &s.mix, false, &self.frost, &groups, 4);
        }
        step("Interface", target, true, &self.compose, &[self.bind(device, &s.mix, &s.page_view, none)], 3);
    }
}
