//! The picture of a window: the scene with the interface on top.
use crate::{
    render::SurfaceSource,
    ui::pass::Pass,
};
use seoul_render::{drawable::Drawable, profile::Clock, scene};
use seoul_ui::core::Patch;
use std::{path::Path, time::Instant};
use wgpu as g;

const OFFSCREEN: g::TextureFormat = g::TextureFormat::Rgba8Unorm;
/// Holds encoded values beyond 1, which is the white of the interface.
const WIDE: g::TextureFormat = g::TextureFormat::Rgba16Float;

/// Where a picture of the scene and the interface come together: a window,
/// or nothing but the files saved from it.
pub struct Screen {
    pub device: g::Device,
    pub queue: g::Queue,
    surface: Option<(g::Surface<'static>, g::SurfaceConfiguration)>,
    pub size: (u32, u32),
    pub interface: Pass,
    /// The surface as it is without [`Self::hdr`]. None where it cannot show
    /// more than white.
    plain: Option<g::TextureFormat>,
    /// When the window was asked for each next picture and the milliseconds
    /// until it came, since the last look. Absent unless measured.
    pub waits: Option<Vec<(Instant, f64)>>,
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
        let mut plain = None;
        let surface = match surface {
            Some(s) => {
                let mut config = s
                    .get_default_config(&adapter, size.0, size.1)
                    .ok_or("지원하지 않는 창 표면")?;
                // The scene and the interface hold display values already.
                config.format = config.format.remove_srgb_suffix();
                config.present_mode = g::PresentMode::Fifo;
                s.configure(&device, &config);
                let wide = s.get_capabilities(&adapter).format_capabilities;
                plain = wide
                    .iter()
                    .any(|f| f.format == WIDE && f.color_spaces.contains(g::SurfaceColorSpaces::EXTENDED_SRGB))
                    .then_some(config.format);
                Some((s, config))
            }
            None => None,
        };
        let format = surface.as_ref().map_or(OFFSCREEN, |(_, c)| c.format);
        Ok(Self {
            interface: Pass::new(&device, format),
            device,
            queue,
            surface,
            size,
            plain,
            waits: None,
        })
    }

    /// Time the window and the GPU from now on.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn measure(&mut self) {
        self.waits = Some(vec![]);
        self.interface.clock = Some(Clock::new(&self.device, &self.queue));
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.size = (width.max(1), height.max(1));
        if let Some((surface, config)) = &mut self.surface {
            (config.width, config.height) = self.size;
            surface.configure(&self.device, config);
        }
    }

    /// The window can show lights brighter than white, if its display can.
    pub fn deep(&self) -> bool {
        self.plain.is_some()
    }

    /// Whether the surface takes values beyond white from now on.
    pub fn hdr(&mut self, on: bool) {
        let (Some((surface, config)), Some(plain)) = (&mut self.surface, self.plain) else {
            return;
        };
        let format = if on { WIDE } else { plain };
        if config.format == format {
            return;
        }
        config.format = format;
        config.color_space = if on { g::SurfaceColorSpace::ExtendedSrgb } else { g::SurfaceColorSpace::Auto };
        surface.configure(&self.device, config);
        self.interface.repaint_in(format);
    }

    /// Take over what has changed in the interface.
    pub fn apply(&mut self, patch: &Patch) {
        // Creates the texture which the patch goes to.
        self.interface.resize(self.size);
        self.interface.apply(&self.queue, patch);
    }

    /// `scene` is what `Renderer::output` gives, or None without a scene.
    fn compose(&mut self, scene: Option<&g::Texture>, target: &g::TextureView) {
        self.interface.resize(self.size);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let scene = scene.map(|s| s.create_view(&Default::default()));
        self.interface.draw(&mut encoder, scene.as_ref(), target);
        self.queue.submit([encoder.finish()]);
        if let Some(clock) = &mut self.interface.clock {
            clock.sent();
        }
    }

    pub fn present(&mut self, scene: Option<&g::Texture>) {
        let Some((surface, config)) = &self.surface else {
            return;
        };
        let asked = self.waits.is_some().then(Instant::now);
        let next = surface.get_current_texture();
        if let (Some(waits), Some(asked)) = (&mut self.waits, asked) {
            waits.push((asked, asked.elapsed().as_secs_f64() * 1e3));
        }
        let frame = match next {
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

    /// Like [`Self::present`], but the picture before is seen for at least
    /// `least` seconds. The GPU gets the work at once all the same.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn present_late(&mut self, scene: Option<&g::Texture>, least: Option<f64>) {
        let Some(least) = least else { return self.present(scene) };
        let Some((surface, config)) = &self.surface else { return };
        let asked = Instant::now();
        let Some(next) = Drawable::next(surface, &self.device, config) else { return self.present(scene) };
        if let Some(waits) = &mut self.waits {
            waits.push((asked, asked.elapsed().as_secs_f64() * 1e3));
        }
        self.compose(scene, &next.texture.create_view(&Default::default()));
        self.queue.submit([next.show(&self.device, least)]);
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
