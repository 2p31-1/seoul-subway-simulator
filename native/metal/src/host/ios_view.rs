//! Draws the scene packets of the web page on iOS into a CAMetalLayer. The
//! page (`native/ios/Scene`) runs the web game in WebKit, whose process has
//! JIT; apps cannot enable it for their own JavaScriptCore. One thread owns
//! the view and makes every call.
use crate::{
    host::gaps::Gaps,
    render::{SurfaceSource, web::scene::Renderer},
};
use std::ffi::{CStr, c_char, c_void};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use wgpu as g;

/// Counters of the latest packets, for measurements.
const KEPT: usize = 4096;
/// Only complete scenes are larger than this.
const WHOLE: usize = 1 << 24;

pub struct View {
    renderer: Renderer,
    surface: g::Surface<'static>,
    config: g::SurfaceConfiguration,
    pipeline: g::RenderPipeline,
    /// The picture on screen is older than the scene.
    stale: bool,
    error: String,
    packets: usize,
    frames: usize,
    skipped: std::collections::BTreeMap<String, usize>,
    /// Milliseconds in apply, in render, and until the GPU finished.
    times: [Vec<f64>; 2],
    gpu: Arc<Mutex<Vec<f64>>>,
    /// Pictures the GPU has not finished.
    queued: Arc<AtomicUsize>,
    late: Gaps,
}

fn keep(list: &mut Vec<f64>, start: Instant) {
    if list.len() >= KEPT {
        list.drain(..KEPT / 2);
    }
    list.push(start.elapsed().as_secs_f64() * 1e3);
}

impl View {
    fn new(source: SurfaceSource, public: PathBuf) -> Result<Self, String> {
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
            .get_default_config(&adapter, 16, 16)
            .ok_or("지원하지 않는 화면")?;
        // The picture is already sRGB-encoded.
        config.format = g::TextureFormat::Bgra8Unorm;
        config.present_mode = g::PresentMode::Fifo;
        let pipeline = pipeline(&device, config.format);
        let mut renderer = Renderer::new(device, queue, public);
        renderer.live();
        Ok(Self {
            renderer,
            surface,
            config,
            pipeline,
            stale: false,
            error: String::new(),
            packets: 0,
            frames: 0,
            skipped: Default::default(),
            times: Default::default(),
            gpu: Default::default(),
            queued: Default::default(),
            late: Default::default(),
        })
    }

    /// A packet which starts with everything replaces the previous scene.
    fn apply(&mut self, data: &[u8]) -> Result<(), String> {
        let start = Instant::now();
        self.renderer.apply(data)?;
        self.stale = true;
        self.packets += 1;
        keep(&mut self.times[0], start);
        // The page shows a new trip when this call returns: have its first
        // picture on screen, with the shaders compiled.
        if data.len() > WHOLE {
            self.frame();
            self.renderer.wait();
        }
        Ok(())
    }

    /// Draw if the scene changed. The layer gets the size of the web canvas
    /// and the system scales it to the view, as the browser does.
    fn frame(&mut self) -> bool {
        if !self.stale {
            return false;
        }
        // A slow GPU would otherwise collect several pictures and show every
        // touch that much later. The next one has the latest scene anyway.
        let _ = self.renderer.gpu.device.poll(g::PollType::Poll);
        if self.queued.load(Ordering::Relaxed) >= 2 {
            return false;
        }
        let size = self.renderer.size().map(|v| v.max(1));
        if size != [self.config.width, self.config.height] {
            [self.config.width, self.config.height] = size;
            self.surface.configure(&self.renderer.gpu.device, &self.config);
        }
        let start = Instant::now();
        let stats = self.renderer.render(size);
        keep(&mut self.times[1], start);
        if !stats.skipped.is_empty() {
            self.skipped = stats.skipped;
        }
        let shown = self.present();
        self.stale = !shown || self.renderer.unfinished();
        self.queued.fetch_add(1, Ordering::Relaxed);
        let (gpu, queued) = (self.gpu.clone(), self.queued.clone());
        self.renderer.gpu.queue.on_submitted_work_done(move || {
            queued.fetch_sub(1, Ordering::Relaxed);
            keep(&mut gpu.lock().unwrap_or_else(|e| e.into_inner()), start);
        });
        if shown {
            self.frames += 1;
            self.late.picture();
        }
        shown
    }

    fn present(&mut self) -> bool {
        use g::CurrentSurfaceTexture::{Lost, Outdated, Suboptimal, Success};
        let target = match self.surface.get_current_texture() {
            Success(t) | Suboptimal(t) => t,
            Outdated | Lost => {
                self.surface
                    .configure(&self.renderer.gpu.device, &self.config);
                return false;
            }
            _ => return false,
        };
        let Some(picture) = self.renderer.output() else {
            return false;
        };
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
                    ops: g::Operations {
                        load: g::LoadOp::Clear(g::Color::BLACK),
                        store: g::StoreOp::Store,
                    },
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

    fn describe(&self) -> String {
        // Median, 95 % and maximum, without the first which builds it all.
        let spread = |list: &[f64]| {
            let mut list: Vec<f64> = list.iter().skip(1).copied().collect();
            list.sort_by(f64::total_cmp);
            [0.5, 0.95, 1.].map(|q| {
                let at = ((list.len().max(1) - 1) as f64 * q) as usize;
                (list.get(at).copied().unwrap_or(0.) * 10.).round() / 10.
            })
        };
        let gpu = self.gpu.lock().unwrap_or_else(|e| e.into_inner());
        serde_json::json!({
            "error": self.error,
            "packets": self.packets,
            "frames": self.frames,
            "size": self.renderer.size(),
            "skipped": self.skipped,
            "apply_ms": spread(&self.times[0]),
            "render_ms": spread(&self.times[1]),
            "gpu_ms": spread(&gpu),
            "late": self.late.list,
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

/// A closed stderr must not abort the app.
fn log(text: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "장면: {text}");
}

/// NULL on failure; the reason goes to stderr.
///
/// # Safety
/// `layer` is a live `CAMetalLayer *` which outlives the view.
/// `resource_dir` is NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_web_create(
    layer: *mut c_void,
    resource_dir: *const c_char,
) -> *mut View {
    let made = unsafe { (SurfaceSource::metal_layer(layer), owned(resource_dir)) };
    let (Some(source), Some(dir)) = made else {
        return std::ptr::null_mut();
    };
    crate::set_resource_dir(PathBuf::from(&dir));
    match View::new(source, dir.into()) {
        Ok(view) => Box::into_raw(Box::new(view)),
        Err(e) => {
            log(&e);
            std::ptr::null_mut()
        }
    }
}

/// Takes one `.scn` packet. False if it could not be used; the scene then
/// needs a complete packet (`host.resync`).
///
/// # Safety
/// `view` is NULL or a handle from `seoul_metal_web_create`; `bytes` points
/// to `len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_web_packet(view: *mut View, bytes: *const u8, len: usize) -> bool {
    let Some(view) = (unsafe { view.as_mut() }) else {
        return false;
    };
    if bytes.is_null() {
        return false;
    }
    match view.apply(unsafe { std::slice::from_raw_parts(bytes, len) }) {
        Ok(()) => true,
        Err(e) => {
            log(&e);
            view.error = e;
            false
        }
    }
}

/// Draws and presents if the scene changed. Returns whether it did.
///
/// # Safety
/// `view` as above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_web_frame(view: *mut View) -> bool {
    unsafe { view.as_mut() }.is_some_and(View::frame)
}

/// Counters as JSON; times are [median, 95 %, maximum] in ms. Same buffer
/// convention as the other getters.
///
/// # Safety
/// `view` as above; `buf` is NULL or writable for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_web_status(view: *const View, buf: *mut c_char, cap: usize) -> usize {
    let Some(view) = (unsafe { view.as_ref() }) else {
        return 0;
    };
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
