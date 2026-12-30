//! The last pass of a frame: scene, frosted panels, interface.
use seoul_render::profile::{Clock, LAST, Stamp};
use seoul_ui::core::{Glass, Patch};
use wgpu as g;

const PLAIN: g::TextureFormat = g::TextureFormat::Rgba8Unorm;

struct Sized {
    size: (u32, u32),
    page: g::Texture,
    page_view: g::TextureView,
}
/// Draws the scene, the panels and the interface straight into the target.
/// All of them hold display values, which is what browsers blend and blur, so
/// the target must not encode them again. The only pictures of the size of the
/// window are the scene of the renderer and the page.
pub struct Pass {
    capture: g::RenderPipeline,
    reduce: g::RenderPipeline,
    hide: g::RenderPipeline,
    smear: g::RenderPipeline,
    /// Panels in the target, and in the small picture which others blur.
    frost: [g::RenderPipeline; 2],
    write: g::RenderPipeline,
    layout: g::BindGroupLayout,
    sampler: g::Sampler,
    blank: g::TextureView,
    sized: Option<Sized>,
    /// A quarter of the size, taken in order by the steps of a frame.
    small: Vec<g::TextureView>,
    glass: Vec<Glass>,
    /// What the interface hides below each panel.
    shades: Vec<Option<g::TextureView>>,
    device: g::Device,
    /// The page texture has no complete picture yet.
    stale: bool,
    /// Times [`Self::draw`] on the GPU, for measurements on a device.
    pub clock: Option<Clock>,
}
/// A pipeline, what it reads and its vertices.
type Step<'a> = (&'a g::RenderPipeline, g::BindGroup, u32);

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
        assert!(!format.is_srgb(), "{format:?} would encode display values again");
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
            capture: pipeline("screen", "capture", format, None),
            reduce: pipeline("screen", "reduce", PLAIN, None),
            hide: pipeline("screen", "hide", PLAIN, None),
            smear: pipeline("screen", "smear", PLAIN, None),
            frost: [format, PLAIN].map(|f| pipeline("quad", "frost", f, Some(g::BlendState::ALPHA_BLENDING))),
            write: pipeline("screen", "write", format, Some(g::BlendState::PREMULTIPLIED_ALPHA_BLENDING)),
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
            sized: None,
            small: Vec::new(),
            glass: Vec::new(),
            shades: Vec::new(),
            device: device.clone(),
            stale: true,
            clock: None,
        }
    }

    /// Draw into targets of this format from now on.
    pub fn repaint_in(&mut self, format: g::TextureFormat) {
        let made = Self::new(&self.device, format);
        let old = std::mem::replace(self, made);
        (self.sized, self.small, self.glass, self.shades, self.stale) = (old.sized, old.small, old.glass, old.shades, old.stale);
        self.clock = old.clock;
    }

    /// Pixels of the target from now on.
    pub fn resize(&mut self, size: (u32, u32)) {
        if self.sized.as_ref().is_none_or(|s| s.size != size) {
            let page = texture(&self.device, "Interface", size, PLAIN, g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST);
            self.sized = Some(Sized { size, page_view: page.create_view(&Default::default()), page });
            self.small.clear();
            self.stale = true;
            self.glass.clear();
        }
    }

    fn bind(&self, source: &g::TextureView, page: &g::TextureView, data: [f32; 12]) -> g::BindGroup {
        use g::util::DeviceExt;
        let uniform = self.device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("Interface step"),
            contents: bytemuck::cast_slice(&data),
            usage: g::BufferUsages::UNIFORM,
        });
        self.device.create_bind_group(&g::BindGroupDescriptor {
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
    /// The next small picture of this frame.
    fn small(&mut self, next: &mut usize, (w, h): (u32, u32)) -> g::TextureView {
        if *next == self.small.len() {
            let drawn = g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::RENDER_ATTACHMENT;
            self.small.push(texture(&self.device, "Quarter scene", (w, h), PLAIN, drawn).create_view(&Default::default()));
        }
        *next += 1;
        self.small[*next - 1].clone()
    }
    /// Panel `i` on a picture which is as many times smaller than the target.
    fn panel(&self, i: usize, blurred: &g::TextureView, [w, h]: [f32; 2], [across, down]: [f32; 2]) -> g::BindGroup {
        let p = &self.glass[i];
        let [x, y, u, v] = p.rect;
        let data = [x / across, y / down, u / across, v / down, p.radius / across, p.opacity, w / across, h / down, 0., 0., 0., 0.];
        self.bind(blurred, &self.blank, data)
    }
    /// The blurred picture below each panel. The first pass takes `begin`.
    fn blur(&mut self, encoder: &mut g::CommandEncoder, scene: Option<&g::TextureView>, full: (u32, u32), begin: &mut Option<Stamp>) -> Vec<g::TextureView> {
        let none = [0.; 12];
        let mut blurred: Vec<g::TextureView> = Vec::with_capacity(self.glass.len());
        if self.glass.is_empty() {
            self.small.clear();
            return blurred;
        }
        let (w, h) = (full.0.div_ceil(4), full.1.div_ceil(4));
        let size = [full.0 as f32, full.1 as f32];
        let by = [size[0] / w as f32, size[1] / h as f32];
        let mut next = 0;
        let under = self.small(&mut next, (w, h));
        let steps: Vec<Step> = scene.iter().map(|s| (&self.reduce, self.bind(s, &self.blank, none), 3)).collect();
        draw(encoder, "Quarter", &under, true, &steps, begin.take());
        // Blurs of the same picture, by their deviation, and that picture.
        let mut soft: Vec<(f32, g::TextureView)> = Vec::new();
        let mut source = under.clone();
        // Panels which `under` does not show yet.
        let mut drawn = 0;
        for i in 0..self.glass.len() {
            let shade = self.shades[i].clone();
            // Panels on a veil blur what it shows.
            if shade.is_some() || i > 0 && self.shades[i - 1].is_some() {
                soft.clear();
                let steps: Vec<Step> = (drawn..i).map(|j| (&self.frost[1], self.panel(j, &blurred[j], size, by), 4)).collect();
                if !steps.is_empty() {
                    draw(encoder, "Panels below", &under, false, &steps, None);
                }
                drawn = i;
                source = under.clone();
            }
            if let (Some(mask), Some(shade)) = (&shade, self.glass[i].shade.clone()) {
                let span = |size: f32, n: u32| size / (n * shade.step) as f32;
                let mut data = none;
                data[..2].copy_from_slice(&[span(size[0], shade.size.0), span(size[1], shade.size.1)]);
                source = self.small(&mut next, (w, h));
                draw(encoder, "Seen", &source, true, &[(&self.hide, self.bind(&under, mask, data), 3)], None);
            }
            let sigma = self.glass[i].sigma;
            if soft.iter().all(|b| b.0 != sigma) {
                let mut from = source.clone();
                for direction in [[1., 0.], [0., 1.]] {
                    let view = self.small(&mut next, (w, h));
                    let mut data = none;
                    data[8..11].copy_from_slice(&[direction[0], direction[1], (sigma / 4.).max(0.3)]);
                    draw(encoder, "Blur", &view, true, &[(&self.smear, self.bind(&from, &self.blank, data), 3)], None);
                    from = view;
                }
                soft.push((sigma, from));
            }
            blurred.push(soft.iter().find(|b| b.0 == sigma).unwrap().1.clone());
        }
        // Closed sheets do not keep theirs.
        self.small.truncate(next);
        blurred
    }
    /// Draw the scene, which starts at the bottom, and the interface applied
    /// last into `target`.
    pub fn draw(&mut self, encoder: &mut g::CommandEncoder, scene: Option<&g::TextureView>, target: &g::TextureView) {
        let full = self.sized.as_ref().expect("resize() comes first").size;
        let mut begin = self.clock.as_mut().and_then(|clock| {
            clock.begin(encoder, false);
            clock.stamp("Interface")
        });
        let blurred = self.blur(encoder, scene, full, &mut begin);
        let end = self.clock.as_mut().and_then(|clock| clock.stamp(LAST));
        let stamp = match begin {
            Some(begin) => Some(begin.until(end)),
            None => end,
        };
        let size = [full.0 as f32, full.1 as f32];
        let page = &self.sized.as_ref().unwrap().page_view;
        let mut steps: Vec<Step> = scene.iter().map(|s| (&self.capture, self.bind(s, &self.blank, [0.; 12]), 3)).collect();
        steps.extend(blurred.iter().enumerate().map(|(i, b)| (&self.frost[0], self.panel(i, b, size, [1.; 2]), 4)));
        steps.push((&self.write, self.bind(page, &self.blank, [0.; 12]), 3));
        draw(encoder, "Interface", target, true, &steps, stamp);
    }
}

fn draw(encoder: &mut g::CommandEncoder, label: &str, view: &g::TextureView, clear: bool, steps: &[Step], stamp: Option<Stamp>) {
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
        timestamp_writes: stamp.as_ref().map(Stamp::writes),
        ..Default::default()
    });
    for (pipeline, group, vertices) in steps {
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..*vertices, 0..1);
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
        let mut pass = Pass::new(&device, PLAIN);
        pass.resize((w, h));
        assert!(pass.needs_full());
        let mut scene: Vec<u8> = (0..h)
            .flat_map(|_| (0..w).flat_map(|x| [if x < w / 2 { 0 } else { 255 }; 3].into_iter().chain([255])))
            .collect();
        // One white pixel at the left end of its last row, which is the top.
        scene[((h - 1) * w * 4) as usize..][..4].fill(255);
        let shown = texture(&device, "Scene", (w, h), PLAIN, g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST);
        let layout = |row| g::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(row),
            rows_per_image: None,
        };
        queue.write_texture(shown.as_image_copy(), &scene, layout(w * 4), shown.size());
        let shown = shown.create_view(&Default::default());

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

        let show = |pass: &mut Pass| {
            let target = texture(&device, "Target", (w, h), PLAIN, g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC);
            let mut encoder = device.create_command_encoder(&Default::default());
            pass.draw(&mut encoder, Some(&shown), &target.create_view(&Default::default()));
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
        let data = show(&mut pass);
        let at = |x: u32, y: u32| data[((y * w + x) * 4) as usize];
        assert_eq!((at(100, 50), at(200, 50)), (0, 255), "sharp outside the panel");
        assert_eq!((at(0, 0), at(0, 63)), (255, 0), "upright");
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
        let shade = seoul_ui::core::Shade { size: (w, h), step: 1, alpha };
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
            let seen = show(&mut pass)[((32 * w + 120) * 4) as usize];
            assert!(seen.abs_diff(expected) < 5, "{seen} {expected}");
        }

        // Beyond the left edge lies the mirrored scene with another white
        // half: 2 * 255 * cdf(-2), and not half of it as with the last column
        // repeated.
        veil.glass[0].sigma = 64.;
        veil.glass[0].shade = None;
        pass.apply(&queue, &veil);
        let seen = show(&mut pass)[(32 * w * 4) as usize];
        assert!(seen.abs_diff(12) < 3, "{seen}");
    }

    /// With and without a panel, whose blur is then the first pass.
    #[test]
    fn a_clock_times_every_pass_and_changes_no_pixel() {
        let instance = g::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
        let wanted = g::DeviceDescriptor { required_features: g::Features::TIMESTAMP_QUERY, ..Default::default() };
        let (device, queue) = pollster::block_on(adapter.request_device(&wanted)).unwrap();
        let (w, h) = (256u32, 64u32);
        let mut pass = Pass::new(&device, PLAIN);
        let usage = g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC;
        let target = texture(&device, "Target", (w, h), PLAIN, usage);
        let buffer = device.create_buffer(&g::BufferDescriptor {
            label: None,
            size: u64::from(w * h * 4),
            usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None };
        let show = |pass: &mut Pass| {
            let mut encoder = device.create_command_encoder(&Default::default());
            pass.draw(&mut encoder, None, &target.create_view(&Default::default()));
            encoder.copy_texture_to_buffer(target.as_image_copy(), g::TexelCopyBufferInfo { buffer: &buffer, layout }, target.size());
            queue.submit([encoder.finish()]);
            if let Some(clock) = &mut pass.clock {
                clock.sent();
            }
            buffer.map_async(g::MapMode::Read, .., |r| r.unwrap());
            device.poll(g::PollType::wait_indefinitely()).unwrap();
            let data = buffer.slice(..).get_mapped_range().unwrap().to_vec();
            buffer.unmap();
            data
        };
        for opacity in [None, Some(1.)] {
            let glass = opacity.map(|opacity| Glass { rect: [64., 0., 128., 32.], radius: 8., sigma: 16., opacity, shade: None });
            let pixels = (0..w * h * 4).map(|i| (i % 64) as u8).collect();
            pass.clock = None;
            pass.resize((w, h));
            pass.apply(&queue, &Patch { size: (w, h), rect: [0, 0, w as i32, h as i32], pixels, glass: glass.into_iter().collect() });
            let plain = show(&mut pass);
            let mut clock = Clock::new(&device, &queue);
            clock.spans = Some(vec![]);
            pass.clock = Some(clock);
            for _ in 0..5 {
                assert!(show(&mut pass) == plain, "{opacity:?}");
            }
            // One comes out two pictures after its own.
            let spans = pass.clock.take().unwrap().spans.unwrap();
            assert!(spans.len() >= 2 && spans.iter().all(|[from, to]| from < to), "{spans:?}");
        }
    }
}
