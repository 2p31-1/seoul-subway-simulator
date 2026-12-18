//! Draws web scene packets into a CAMetalLayer. Experimental: the app opens
//! it with the launch argument `-SceneWeb`, beside the usual engine, until
//! the running game drives the web scene. All calls come from the main
//! thread.
use super::ios_web::{Command, Event, Host};
use crate::render::{SurfaceSource, web::scene::Renderer};
use std::ffi::{CStr, c_char, c_void};
use std::path::PathBuf;
use std::time::Instant;
use wgpu as g;

/// Longest step of the simulation after a stall, as the web game does.
const STEP: f64 = 0.1;

pub struct View {
    host: Host,
    renderer: Renderer,
    surface: g::Surface<'static>,
    config: g::SurfaceConfiguration,
    pipeline: g::RenderPipeline,
    pose: String,
    /// Time not yet covered by a requested frame.
    owed: f64,
    last: Option<f64>,
    ready: bool,
    drawn: bool,
    losses: u32,
    status: String,
    /// Milliseconds spent in apply and render, one entry per packet.
    times: Vec<[f64; 2]>,
}

impl View {
    fn new(source: SurfaceSource, size: [u32; 2], public: PathBuf, pose: String) -> Result<Self, String> {
        let mut desc = g::InstanceDescriptor::new_without_display_handle();
        desc.backends = g::Backends::METAL;
        let instance = g::Instance::new(desc);
        let surface = source
            .create(&instance)
            .map_err(|e| e.to_string())?
            .ok_or("화면 레이어가 없습니다.")?;
        let adapter = pollster::block_on(instance.request_adapter(&g::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            power_preference: g::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .map_err(|e| format!("Metal GPU: {e}"))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&Renderer::device(&adapter)))
                .map_err(|e| format!("Metal device: {e}"))?;
        let mut config = surface
            .get_default_config(&adapter, size[0].max(1), size[1].max(1))
            .ok_or("지원하지 않는 화면")?;
        // The picture is already sRGB-encoded.
        config.format = g::TextureFormat::Bgra8Unorm;
        config.present_mode = g::PresentMode::Fifo;
        surface.configure(&device, &config);
        let pipeline = pipeline(&device, config.format);
        let renderer = Renderer::new(device, queue, public.clone());
        let host = Host::spawn(public);
        host.send(Command::Open(pose.clone()));
        Ok(Self {
            host,
            renderer,
            surface,
            config,
            pipeline,
            pose,
            owed: 0.,
            last: None,
            ready: false,
            drawn: false,
            losses: 0,
            status: String::new(),
            times: Vec::new(),
        })
    }

    fn resize(&mut self, size: [u32; 2]) {
        let [w, h] = size.map(|v| v.max(1));
        if [w, h] != [self.config.width, self.config.height] {
            (self.config.width, self.config.height) = (w, h);
            self.surface.configure(&self.renderer.gpu.device, &self.config);
            self.drawn = false;
        }
    }

    /// Take finished packets, ask for the next one and draw when the picture
    /// changed. The previous scene stays on screen while one is being built.
    fn frame(&mut self, now: f64) -> Result<bool, String> {
        let step = self.last.replace(now).map_or(0., |last| (now - last).clamp(0., STEP));
        let mut changed = false;
        while let Some(event) = self.host.poll() {
            match event {
                Event::Progress(text) => self.status = text,
                Event::Ready => {
                    self.ready = true;
                    self.owed = 0.;
                    self.status.clear();
                }
                Event::State(_) => {}
                Event::Packet(data) if data.is_empty() => {}
                Event::Packet(data) => {
                    let start = Instant::now();
                    self.renderer.apply(&data)?;
                    self.times.push([start.elapsed().as_secs_f64() * 1e3, 0.]);
                    changed = true;
                }
                Event::Error(text) => return Err(text),
                Event::Lost => {
                    self.ready = false;
                    self.losses += 1;
                    if self.losses > 3 {
                        return Err("장면 프로세스가 되풀이해 종료되었습니다.".into());
                    }
                    // A new page numbers its records from one again.
                    let Renderer { gpu, .. } = &self.renderer;
                    let (device, queue) = (gpu.device.clone(), gpu.queue.clone());
                    let public = crate::resource_dir().map(PathBuf::from).unwrap_or_default();
                    self.renderer = Renderer::new(device, queue, public);
                    self.host.send(Command::Open(self.pose.clone()));
                }
            }
        }
        if self.ready {
            self.owed = (self.owed + step).min(STEP);
            if self.host.send(Command::Frame(self.owed)) {
                self.owed = 0.;
            }
        }
        if !changed && (self.drawn || self.renderer.output().is_none()) {
            return Ok(false);
        }
        let start = Instant::now();
        self.renderer.render([self.config.width, self.config.height]);
        if let Some(t) = self.times.last_mut() {
            t[1] = start.elapsed().as_secs_f64() * 1e3;
        }
        self.drawn = self.present();
        Ok(self.drawn)
    }

    fn present(&mut self) -> bool {
        use g::CurrentSurfaceTexture::{Outdated, Lost, Suboptimal, Success};
        let target = match self.surface.get_current_texture() {
            Success(t) | Suboptimal(t) => t,
            Outdated | Lost => {
                self.surface.configure(&self.renderer.gpu.device, &self.config);
                return false;
            }
            _ => return false,
        };
        let Some(picture) = self.renderer.output() else { return false };
        let device = &self.renderer.gpu.device;
        let group = device.create_bind_group(&g::BindGroupDescriptor {
            label: Some("present"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[g::BindGroupEntry {
                binding: 0,
                resource: g::BindingResource::TextureView(&picture.create_view(&Default::default())),
            }],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("present"),
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view: &target.texture.create_view(&Default::default()),
                    depth_slice: None,
                    resolve_target: None,
                    ops: g::Operations { load: g::LoadOp::Clear(g::Color::BLACK), store: g::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        let queue = &self.renderer.gpu.queue;
        queue.submit([encoder.finish()]);
        queue.present(target);
        true
    }

    /// Progress text, then counters for measurements.
    fn describe(&self) -> String {
        let at = |k: usize, q: f64| {
            let mut list: Vec<f64> = self.times.iter().skip(1).map(|t| t[k]).collect();
            list.sort_by(f64::total_cmp);
            list.get(((list.len().max(1) - 1) as f64 * q) as usize).copied().unwrap_or(0.)
        };
        let rounded = |v: f64| (v * 10.).round() / 10.;
        serde_json::json!({
            "status": self.status,
            "ready": self.ready,
            "packets": self.times.len(),
            "losses": self.losses,
            "apply_ms": [rounded(at(0, 0.5)), rounded(at(0, 0.95)), rounded(at(0, 1.))],
            "render_ms": [rounded(at(1, 0.5)), rounded(at(1, 0.95)), rounded(at(1, 1.))],
        })
        .to_string()
    }
}

/// One triangle over the screen. Row 0 of the picture is the bottom one.
fn pipeline(device: &g::Device, format: g::TextureFormat) -> g::RenderPipeline {
    let module = device.create_shader_module(g::ShaderModuleDescriptor {
        label: Some("present"),
        source: g::ShaderSource::Wgsl(
            "@group(0) @binding(0) var picture: texture_2d<f32>;
            @vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
                return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
            }
            @fragment fn copy(@builtin(position) at: vec4f) -> @location(0) vec4f {
                let size = textureDimensions(picture);
                let p = min(vec2u(at.xy), size - 1u);
                return vec4f(textureLoad(picture, vec2u(p.x, size.y - 1u - p.y), 0).rgb, 1.);
            }"
            .into(),
        ),
    });
    device.create_render_pipeline(&g::RenderPipelineDescriptor {
        label: Some("present"),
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
            entry_point: Some("copy"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

unsafe fn owned(text: *const c_char) -> Option<String> {
    if text.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(text) }.to_str().ok().map(str::to_owned)
}

/// NULL on failure; the reason goes to stderr.
///
/// # Safety
/// `layer` is a live `CAMetalLayer *` which outlives the view. The strings
/// are NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_web_create(
    layer: *mut c_void,
    width_px: u32,
    height_px: u32,
    resource_dir: *const c_char,
    pose_json: *const c_char,
) -> *mut View {
    let made = unsafe { (SurfaceSource::metal_layer(layer), owned(resource_dir), owned(pose_json)) };
    let (Some(source), Some(dir), Some(pose)) = made else { return std::ptr::null_mut() };
    crate::set_resource_dir(PathBuf::from(&dir));
    match View::new(source, [width_px, height_px], dir.into(), pose) {
        Ok(view) => Box::into_raw(Box::new(view)),
        Err(e) => {
            log(&e);
            std::ptr::null_mut()
        }
    }
}

/// A closed stderr must not abort the app.
fn log(text: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "장면: {text}");
}

/// Call once per display tick. 0 presented, 1 nothing new, 2 error.
///
/// # Safety
/// `view` is NULL or a handle from `seoul_metal_web_create`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_web_frame(
    view: *mut View,
    width_px: u32,
    height_px: u32,
    timestamp_s: f64,
) -> u32 {
    let Some(view) = (unsafe { view.as_mut() }) else { return 2 };
    view.resize([width_px, height_px]);
    match view.frame(timestamp_s) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            log(&e);
            view.status = e;
            2
        }
    }
}

/// `{"status","ready","packets","losses","apply_ms","render_ms"}`; the times
/// are [median, 95 %, maximum]. Same buffer convention as the other getters.
///
/// # Safety
/// `view` as above; `buf` is NULL or writable for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_web_status(view: *const View, buf: *mut c_char, cap: usize) -> usize {
    let Some(view) = (unsafe { view.as_ref() }) else { return 0 };
    let text = view.describe();
    if !buf.is_null() && text.len() < cap {
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), buf.cast(), text.len());
            *buf.add(text.len()) = 0;
        }
    }
    text.len()
}

/// # Safety
/// `view` is NULL or a handle from `seoul_metal_web_create`, destroyed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_web_destroy(view: *mut View) {
    if !view.is_null() {
        drop(unsafe { Box::from_raw(view) });
    }
}
