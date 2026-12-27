//! The picture of a window: the scene with the interface on top.
use crate::{
    render::SurfaceSource,
    ui::pass::Pass,
};
use seoul_render::scene;
use seoul_ui::core::Patch;
use std::path::Path;
use wgpu as g;

const OFFSCREEN: g::TextureFormat = g::TextureFormat::Rgba8UnormSrgb;

/// Where a picture of the scene and the interface come together: a window,
/// or nothing but the files saved from it.
pub struct Screen {
    pub device: g::Device,
    pub queue: g::Queue,
    surface: Option<(g::Surface<'static>, g::SurfaceConfiguration)>,
    pub size: (u32, u32),
    pub interface: Pass,
    blit: g::RenderPipeline,
    layout: g::BindGroupLayout,
}

impl Screen {
    pub fn new(source: SurfaceSource, size: (u32, u32)) -> Result<Self, String> {
        let mut desc = g::InstanceDescriptor::new_without_display_handle();
        desc.backends = g::Backends::METAL;
        let instance = g::Instance::new(desc);
        let surface = source
            .create(&instance)
            .map_err(|e| format!("창 표면: {e}"))?;
        let adapter = pollster::block_on(instance.request_adapter(&g::RequestAdapterOptions {
            compatible_surface: surface.as_ref(),
            power_preference: g::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .map_err(|e| format!("Metal GPU: {e}"))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&scene::Renderer::device(&adapter)))
                .map_err(|e| format!("Metal device: {e}"))?;
        let surface = match surface {
            Some(s) => {
                let mut config = s
                    .get_default_config(&adapter, size.0, size.1)
                    .ok_or("지원하지 않는 창 표면")?;
                let formats = s.get_capabilities(&adapter).formats;
                if let Some(format) = formats.into_iter().find(g::TextureFormat::is_srgb) {
                    config.format = format;
                }
                config.present_mode = g::PresentMode::Fifo;
                s.configure(&device, &config);
                Some((s, config))
            }
            None => None,
        };
        let format = surface.as_ref().map_or(OFFSCREEN, |(_, c)| c.format);
        let layout = device.create_bind_group_layout(&g::BindGroupLayoutDescriptor {
            label: Some("Scene"),
            entries: &[g::BindGroupLayoutEntry {
                binding: 0,
                visibility: g::ShaderStages::FRAGMENT,
                ty: g::BindingType::Texture {
                    sample_type: g::TextureSampleType::Float { filterable: false },
                    view_dimension: g::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let module = device.create_shader_module(g::include_wgsl!("screen.wgsl"));
        let blit = device.create_render_pipeline(&g::RenderPipelineDescriptor {
            label: Some("Scene"),
            layout: Some(&device.create_pipeline_layout(&g::PipelineLayoutDescriptor {
                label: Some("Scene"),
                bind_group_layouts: &[Some(&layout)],
                ..Default::default()
            })),
            vertex: g::VertexState {
                module: &module,
                entry_point: Some("cover"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(g::FragmentState {
                module: &module,
                entry_point: Some("show"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        Ok(Self {
            interface: Pass::new(&device, format),
            device,
            queue,
            surface,
            size,
            blit,
            layout,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.size = (width.max(1), height.max(1));
        if let Some((surface, config)) = &mut self.surface {
            (config.width, config.height) = self.size;
            surface.configure(&self.device, config);
        }
    }

    /// Take over what has changed in the interface.
    pub fn apply(&mut self, patch: &Patch) {
        // Creates the texture which the patch goes to.
        self.interface.scene(&self.device, self.size);
        self.interface.apply(&self.queue, patch);
    }

    /// `scene` is what `Renderer::output` gives, or None without a scene.
    fn compose(&mut self, scene: Option<&g::Texture>, target: &g::TextureView) {
        let behind = self.interface.scene(&self.device, self.size);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let picture = scene.map(|texture| {
            self.device.create_bind_group(&g::BindGroupDescriptor {
                label: Some("Scene"),
                layout: &self.layout,
                entries: &[g::BindGroupEntry {
                    binding: 0,
                    resource: g::BindingResource::TextureView(
                        &texture.create_view(&Default::default()),
                    ),
                }],
            })
        });
        {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("Scene"),
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view: &behind,
                    depth_slice: None,
                    resolve_target: None,
                    ops: g::Operations {
                        load: g::LoadOp::Clear(g::Color::BLACK),
                        store: g::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            if let Some(picture) = &picture {
                pass.set_pipeline(&self.blit);
                pass.set_bind_group(0, picture, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        self.interface.draw(&self.device, &mut encoder, target);
        self.queue.submit([encoder.finish()]);
    }

    pub fn present(&mut self, scene: Option<&g::Texture>) {
        let Some((surface, config)) = &self.surface else {
            return;
        };
        let frame = match surface.get_current_texture() {
            g::CurrentSurfaceTexture::Success(frame)
            | g::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            g::CurrentSurfaceTexture::Outdated | g::CurrentSurfaceTexture::Lost => {
                surface.configure(&self.device, config);
                return;
            }
            _ => return,
        };
        self.compose(scene, &frame.texture.create_view(&Default::default()));
        self.queue.present(frame);
    }

    /// Composite off screen and read it back, top row first.
    pub fn save(&mut self, scene: Option<&g::Texture>, path: &Path) -> Result<(), String> {
        let (width, height) = self.size;
        let texture = self.device.create_texture(&g::TextureDescriptor {
            label: Some("Capture"),
            size: g::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format: OFFSCREEN,
            usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        self.compose(scene, &texture.create_view(&Default::default()));
        let stride = (width * 4).next_multiple_of(g::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&g::BufferDescriptor {
            label: Some("Capture"),
            size: u64::from(stride * height),
            usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            g::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: g::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
            },
            texture.size(),
        );
        self.queue.submit([encoder.finish()]);
        buffer.map_async(g::MapMode::Read, .., |r| r.expect("capture"));
        self.device
            .poll(g::PollType::wait_indefinitely())
            .map_err(|e| e.to_string())?;
        let data = buffer.slice(..).get_mapped_range().unwrap();
        let pixels: Vec<u8> = data
            .chunks_exact(stride as usize)
            .flat_map(|row| row[..(width * 4) as usize].iter().copied())
            .collect();
        let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut png = png::Encoder::new(std::io::BufWriter::new(file), width, height);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        // A drive keeps hundreds of pictures.
        png.set_compression(png::Compression::Fast);
        png.write_header()
            .and_then(|mut w| w.write_image_data(&pixels))
            .map_err(|e| e.to_string())?;
        println!("Saved {}", path.display());
        Ok(())
    }
}
