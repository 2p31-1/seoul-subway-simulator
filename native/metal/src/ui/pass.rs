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
    /// What the interface hides below each panel.
    shades: Vec<Option<g::TextureView>>,
    device: g::Device,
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
                // Chromium's blur sees the picture mirrored beyond its edges.
                address_mode_u: g::AddressMode::MirrorRepeat,
                address_mode_v: g::AddressMode::MirrorRepeat,
                ..Default::default()
            }),
            blank: blank.create_view(&Default::default()),
            format,
            sized: None,
            glass: Vec::new(),
            shades: Vec::new(),
            device: device.clone(),
            stale: true,
        }
    }

    /// Where the scene is drawn instead of the window.
    pub fn scene(&mut self, device: &g::Device, size: (u32, u32)) -> g::TextureView {
        if self.sized.as_ref().is_none_or(|s| s.size != size) {
            let drawn = g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::RENDER_ATTACHMENT;
            let view = |label, size| texture(device, label, size, PLAIN, drawn).create_view(&Default::default());
            let written = g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST;
            let page = texture(device, "Interface", size, PLAIN, written);
            self.sized = Some(Sized {
                size,
                // Tests put a picture there.
                scene: texture(device, "Scene", size, self.format, if cfg!(test) { drawn | written } else { drawn }),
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
        if self.glass != patch.glass {
            self.shades = patch.glass.iter().map(|p| self.shade(queue, p)).collect();
            self.glass.clone_from(&patch.glass);
        }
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

    fn shade(&self, queue: &g::Queue, panel: &Glass) -> Option<g::TextureView> {
        let shade = panel.shade.as_ref()?;
        let usage = g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST;
        let mask = texture(&self.device, "Hidden scene", shade.size, g::TextureFormat::R8Unorm, usage);
        let row = g::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(shade.size.0),
            rows_per_image: None,
        };
        queue.write_texture(mask.as_image_copy(), &shade.alpha, row, mask.size());
        Some(mask.create_view(&Default::default()))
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
        let small = (s.size.0.div_ceil(4), s.size.1.div_ceil(4));
        let drawn = g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::RENDER_ATTACHMENT;
        // Blurred pictures of what lies below, by their deviation.
        let mut soft: Vec<(f32, g::TextureView)> = Vec::new();
        let mut reduced = false;
        for (p, shade) in glass.iter().zip(&self.shades) {
            if shade.is_some() || !reduced {
                soft.clear();
                let mut data = none;
                if let Some(shade) = &p.shade {
                    let span = |size: f32, n: u32| size / (n * shade.step) as f32;
                    data[..2].copy_from_slice(&[span(size[0], shade.size.0), span(size[1], shade.size.1)]);
                }
                let hidden = shade.as_ref().unwrap_or(&self.blank);
                step("Quarter", &s.quarter, true, &self.reduce, &[self.bind(device, &s.mix, hidden, data)], 3);
            }
            if soft.iter().all(|b| b.0 != p.sigma) {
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
            let [x, y, w, h] = p.rect;
            let data = [x, y, w, h, p.radius, p.opacity, size[0], size[1], 0., 0., 0., 0.];
            let blurred = &soft.iter().find(|b| b.0 == p.sigma).unwrap().1;
            step("Frosted panel", &s.mix, false, &self.frost, &[self.bind(device, blurred, &self.blank, data)], 4);
            // Panels on a veil blur what it shows.
            reduced = shade.is_none();
        }
        step("Interface", target, true, &self.compose, &[self.bind(device, &s.mix, &s.page_view, none)], 3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scene split into black and white halves, a frosted panel across the
    /// edge and a half transparent page, read back from the target.
    #[test]
    fn blends_display_values_and_blurs_only_below_panels() {
        let instance = g::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
        let (w, h) = (256u32, 64u32);
        let format = g::TextureFormat::Rgba8UnormSrgb;
        let mut pass = Pass::new(&device, format);
        pass.scene(&device, (w, h));
        assert!(pass.needs_full());
        // The scene's bytes are display values in an sRGB texture.
        let scene: Vec<u8> = (0..h)
            .flat_map(|_| (0..w).flat_map(|x| [if x < w / 2 { 0 } else { 255 }; 3].into_iter().chain([255])))
            .collect();
        let s = pass.sized.as_mut().unwrap();
        s.scene = device.create_texture(&g::TextureDescriptor {
            label: None,
            size: s.scene.size(),
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format,
            usage: g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let layout = |row| g::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(row),
            rows_per_image: None,
        };
        queue.write_texture(s.scene.as_image_copy(), &scene, layout(w * 4), s.scene.size());

        let glass = vec![Glass {
            rect: [64., 0., 128., 32.],
            radius: 8.,
            sigma: 16.,
            opacity: 1.,
            shade: None,
        }];
        // Half covered by a grey of 128, premultiplied, in the last column.
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            pixels[((y * w + w - 1) * 4) as usize..][..4].copy_from_slice(&[64, 64, 64, 128]);
        }
        let part = Patch {
            size: (w, h),
            rect: [0, 0, 1, 1],
            pixels: vec![255; 4],
            glass: vec![],
        };
        pass.apply(&queue, &part);
        assert!(pass.needs_full(), "a part cannot fill a new texture");
        let whole = Patch {
            rect: [0, 0, w as i32, h as i32],
            pixels,
            glass,
            ..part.clone()
        };
        pass.apply(&queue, &whole);
        assert!(!pass.needs_full());
        let mut last = part;
        last.rect = [255, 63, 256, 64];
        last.glass.clone_from(&whole.glass);
        pass.apply(&queue, &last);

        let show = |pass: &Pass| {
            let target = texture(&device, "Target", (w, h), format, g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC);
            let mut encoder = device.create_command_encoder(&Default::default());
            pass.draw(&device, &mut encoder, &target.create_view(&Default::default()));
            let buffer = device.create_buffer(&g::BufferDescriptor {
                label: None,
                size: u64::from(w * h * 4),
                usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                target.as_image_copy(),
                g::TexelCopyBufferInfo { buffer: &buffer, layout: layout(w * 4) },
                target.size(),
            );
            queue.submit([encoder.finish()]);
            buffer.map_async(g::MapMode::Read, .., |r| r.unwrap());
            device.poll(g::PollType::wait_indefinitely()).unwrap();
            buffer.slice(..).get_mapped_range().unwrap().to_vec()
        };
        let data = show(&pass);
        let at = |x: u32, y: u32| data[((y * w + x) * 4) as usize];
        assert_eq!((at(100, 50), at(200, 50)), (0, 255), "sharp outside the panel");
        // A gaussian of sigma 16 over the edge at 128: 255 * cdf(-7.5 / 16) and 255 * cdf(8.5 / 16).
        assert!(at(120, 16).abs_diff(82) < 5 && at(136, 16).abs_diff(179) < 5, "{} {}", at(120, 16), at(136, 16));
        assert!(at(127, 16).abs_diff(at(128, 16)) < 8);
        assert_eq!(at(64, 0), 0, "rounded corner");
        // 255 * (1 - 128/255) + 64 in display values, not in linear light.
        assert!(at(255, 10).abs_diff(191) < 2, "{}", at(255, 10));
        assert_eq!(at(255, 63), 255, "a later patch replaces one pixel");

        // A veil over the page. The interface below hides the white half, so
        // none of it may spread to the left.
        let alpha = (0..w * h).map(|i| if i % w < w / 2 { 0 } else { 255 }).collect();
        let shade = super::super::paint::Shade { size: (w, h), step: 1, alpha };
        let mut veil = whole;
        veil.pixels.fill(0);
        for (shade, expected) in [(None, 82u8), (Some(shade.into()), 0)] {
            veil.glass = vec![Glass {
                rect: [0., 0., w as f32, h as f32],
                radius: 0.,
                sigma: 16.,
                opacity: 1.,
                shade,
            }];
            pass.apply(&queue, &veil);
            let seen = show(&pass)[((32 * w + 120) * 4) as usize];
            assert!(seen.abs_diff(expected) < 5, "{seen} {expected}");
        }

        // Beyond the left edge lies the mirrored scene with another white
        // half: 2 * 255 * cdf(-2), and not half of it as with the last column
        // repeated.
        veil.glass[0].sigma = 64.;
        veil.glass[0].shade = None;
        pass.apply(&queue, &veil);
        let seen = show(&pass)[(32 * w * 4) as usize];
        assert!(seen.abs_diff(12) < 3, "{seen}");
    }
}
