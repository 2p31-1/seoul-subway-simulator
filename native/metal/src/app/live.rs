//! The complete web game in a native window: page and scene from the worker
//! thread, drawn by the web scene renderer with the interface on top.
use crate::{
    audio::Sound,
    render::{SurfaceSource, web::scene},
    sim::{
        page::{Setup, wall_clock},
        worker::{Order, Update, Worker},
    },
    ui::{event::Event, pass::Pass},
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};
use wgpu as g;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, ModifiersState, NamedKey, PhysicalKey},
    window::{CursorIcon, Fullscreen, Window, WindowId},
};

/// The same game inside an iOS view, with this module's stage.
#[cfg(any(target_os = "ios", test))]
#[path = "../host/ios_app.rs"]
mod ios_app;

const OFFSCREEN: g::TextureFormat = g::TextureFormat::Rgba8UnormSrgb;

/// GPU side of one window or capture.
struct Stage {
    device: g::Device,
    queue: g::Queue,
    surface: Option<(g::Surface<'static>, g::SurfaceConfiguration)>,
    size: (u32, u32),
    scene: scene::Renderer,
    /// A scene packet has arrived and the trip is displayed.
    shown: bool,
    stale: bool,
    /// Packets which could not be applied.
    failures: usize,
    interface: Pass,
    blit: g::RenderPipeline,
    layout: g::BindGroupLayout,
}

impl Stage {
    fn new(source: SurfaceSource, size: (u32, u32), public: PathBuf) -> Result<Self, String> {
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
        let module = device.create_shader_module(g::include_wgsl!("live.wgsl"));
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
            scene: scene::Renderer::new(device.clone(), queue.clone(), public),
            interface: Pass::new(&device, format),
            device,
            queue,
            surface,
            size,
            shown: false,
            stale: false,
            failures: 0,
            blit,
            layout,
        })
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.size = (width.max(1), height.max(1));
        if let Some((surface, config)) = &mut self.surface {
            (config.width, config.height) = self.size;
            surface.configure(&self.device, config);
        }
        self.stale = true;
    }

    fn apply(&mut self, update: &Update) {
        if let Some(packet) = &update.scene {
            match self.scene.apply(packet) {
                Ok(()) => self.stale = true,
                Err(e) => {
                    self.failures += 1;
                    eprintln!("장면 묶음: {e}");
                }
            }
        }
        if let Some(patch) = &update.interface {
            // Creates the texture which the patch goes to.
            self.interface.scene(&self.device, self.size);
            self.interface.apply(&self.queue, patch);
        }
        for patch in &update.controls {
            self.interface.scene(&self.device, self.size);
            self.interface.apply(&self.queue, patch);
        }
        self.shown = update.status.screen == "trip";
    }

    fn compose(&mut self, target: &g::TextureView) {
        if self.shown && self.stale {
            self.scene.render([self.size.0, self.size.1]);
            self.stale = false;
        }
        let behind = self.interface.scene(&self.device, self.size);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let picture = self.scene.output().filter(|_| self.shown).map(|texture| {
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

    fn present(&mut self) {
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
        self.compose(&frame.texture.create_view(&Default::default()));
        self.queue.present(frame);
    }

    /// Composite off screen and read it back, top row first.
    fn save(&mut self, path: &Path) -> Result<(), String> {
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
        self.compose(&texture.create_view(&Default::default()));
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
        png.write_header()
            .and_then(|mut w| w.write_image_data(&pixels))
            .map_err(|e| e.to_string())?;
        println!("Saved {}", path.display());
        Ok(())
    }
}

/// Mouse and keyboard state translated to calls on the page.
#[derive(Default)]
struct Input {
    at: (f64, f64),
    buttons: u8,
    modifiers: ModifiersState,
}
fn quoted(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}
impl Input {
    fn bits(&self) -> u8 {
        let m = self.modifiers;
        m.shift_key() as u8
            | (m.control_key() as u8) << 1
            | (m.alt_key() as u8) << 2
            | (m.super_key() as u8) << 3
    }
    fn pointer(&self, event: &'static str) -> Order {
        let (x, y) = self.at;
        Order::Event(Event::Pointer { event, x, y, buttons: self.buttons, id: 1, kind: "mouse" })
    }
    /// Fields and open lists see a key first, then the game.
    fn key(&self, code: &str, name: &str, down: bool, repeat: bool) -> String {
        let (code, bits) = (quoted(code), self.bits());
        if down {
            format!(
                "ui.key({code},{},{bits})||game.key({code},true,{repeat},{bits})",
                quoted(name)
            )
        } else {
            format!("game.key({code},false,false,{bits})")
        }
    }
}
/// KeyboardEvent.key for the keys which editing uses.
fn key_name(key: &Key) -> String {
    match key {
        Key::Named(NamedKey::Space) => " ".into(),
        Key::Named(name) => format!("{name:?}"),
        Key::Character(text) => text.to_string(),
        _ => String::new(),
    }
}

/// A trip which begins without the start screen.
pub struct Start {
    pub route: String,
    pub direction: i32,
    /// Station number.
    pub station: String,
    /// Departure in minutes of the day. None keeps the saved choice.
    pub minutes: Option<u16>,
    /// Key of the first view, such as Digit6.
    pub view: &'static str,
}
impl Start {
    fn script(&self) -> String {
        let time = self.minutes.map_or(String::new(), |m| {
            format!("game.set('#start-time','{:02}:{:02}');", m / 60, m % 60)
        });
        format!(
            "{time}game.depart({},{},{},'drive');game.first={}",
            quoted(&self.route),
            self.direction,
            quoted(&self.station),
            quoted(self.view)
        )
    }
}

struct Live {
    start: Option<Start>,
    fullscreen: bool,
    setup: Option<(Setup, (u32, u32))>,
    worker: Option<Worker>,
    stage: Option<Stage>,
    /// Absent in silent runs.
    sound: Option<Sound>,
    window: Option<Arc<Window>>,
    input: Input,
    previous: Instant,
    cursor: String,
    typing: bool,
    /// The input method holds an unfinished syllable and owns the keys.
    composing: bool,
    error: Option<String>,
}

impl Live {
    fn send(&self, order: Order) {
        if let Some(worker) = &self.worker {
            worker.send(order);
        }
    }
    fn script(&self, source: String) {
        if let Some(worker) = &self.worker {
            worker.script(source);
        }
    }
    fn fail(&mut self, el: &ActiveEventLoop, error: String) {
        self.error = Some(error);
        el.exit();
    }
    fn step(&mut self, el: &ActiveEventLoop) {
        let (Some(worker), Some(stage), Some(window)) =
            (&mut self.worker, &mut self.stage, &self.window)
        else {
            return;
        };
        while let Some(update) = worker.poll() {
            match update {
                Ok(update) => {
                    stage.apply(&update);
                    if let Some(sound) = &mut self.sound {
                        sound.play(&update.sounds, &update.tunes);
                    }
                    if self.cursor != update.cursor {
                        self.cursor.clone_from(&update.cursor);
                        window.set_cursor(match update.cursor.as_str() {
                            "pointer" => CursorIcon::Pointer,
                            "text" => CursorIcon::Text,
                            "grab" => CursorIcon::Grab,
                            "grabbing" => CursorIcon::Grabbing,
                            "not-allowed" => CursorIcon::NotAllowed,
                            _ => CursorIcon::Default,
                        });
                    }
                    if self.fullscreen != update.fullscreen {
                        self.fullscreen = update.fullscreen;
                        window.set_fullscreen(
                            self.fullscreen.then_some(Fullscreen::Borderless(None)),
                        );
                    }
                    // The first view waits until the trip has opened.
                    if self.start.is_some() && update.status.stage.as_deref() == Some("on") {
                        self.start = None;
                        worker.script("game.key(game.first,true);game.key(game.first,false)");
                    }
                    if self.typing != update.typing {
                        self.typing = update.typing;
                        window.set_ime_allowed(self.typing);
                    }
                }
                Err(e) => return self.fail(el, e),
            }
        }
        if let Some(sound) = &mut self.sound {
            for call in sound.replies() {
                worker.script(call);
            }
        }
        if stage.interface.needs_full() {
            worker.send(Order::Repaint);
        }
        let now = Instant::now();
        let dt = now.duration_since(self.previous).as_secs_f64();
        self.previous = now;
        worker.advance(dt, wall_clock());
        stage.present();
        window.request_redraw();
    }
}

impl ApplicationHandler for Live {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        let Some((setup, (width, height))) = self.setup.take() else {
            return;
        };
        let size = el
            .primary_monitor()
            .map_or(LogicalSize::new(width as f64, height as f64), |m| {
                super::initial_size(m.size().to_logical(m.scale_factor()))
            });
        let attributes = Window::default_attributes()
            .with_title("서울 지하철 시뮬레이터")
            .with_inner_size(size)
            .with_min_inner_size(LogicalSize::new(640., 400.));
        let window = match el.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(e) => return self.fail(el, e.to_string()),
        };
        let size = window.inner_size();
        match Stage::new(
            SurfaceSource::Window(window.clone()),
            (size.width, size.height),
            setup.public.clone(),
        ) {
            Ok(stage) => self.stage = Some(stage),
            Err(e) => return self.fail(el, e),
        }
        self.worker = Some(Worker::spawn(
            setup,
            (size.width, size.height, window.scale_factor()),
        ));
        if let Some(start) = &self.start {
            self.script(start.script());
        }
        self.previous = Instant::now();
        window.request_redraw();
        self.window = Some(window);
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let scale = window.scale_factor();
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => self.step(el),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                let size = window.inner_size();
                if size.width == 0 || size.height == 0 {
                    return;
                }
                if let Some(stage) = &mut self.stage {
                    stage.resize(size.width, size.height);
                }
                // Leaving through the window's own button.
                let full = window.fullscreen().is_some();
                if full != self.fullscreen {
                    self.fullscreen = full;
                    self.script(format!("game.setFullscreen({full})"));
                }
                if let Some(worker) = &self.worker {
                    worker.send(Order::Size {
                        width: size.width,
                        height: size.height,
                        scale,
                    });
                }
            }
            WindowEvent::Focused(false) => self.send(Order::Event(Event::Blur)),
            WindowEvent::Occluded(hidden) => {
                self.script(format!("game.visibility({})", !hidden));
                // A hidden window steps no page that could pause the sound.
                if let Some(sound) = &self.sound {
                    sound.hold(hidden);
                }
                if !hidden {
                    window.request_redraw();
                }
            }
            WindowEvent::ModifiersChanged(m) => self.input.modifiers = m.state(),
            WindowEvent::CursorMoved { position, .. } => {
                let at = position.to_logical::<f64>(scale);
                self.input.at = (at.x, at.y);
                self.send(self.input.pointer("pointermove"));
            }
            WindowEvent::CursorLeft { .. } => self.send(self.input.pointer("pointerleave")),
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                let down = state == ElementState::Pressed;
                self.input.buttons = down.into();
                self.send(
                    self.input
                        .pointer(if down { "pointerdown" } else { "pointerup" }),
                );
            }
            // Down is positive in the browser and negative here.
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (f64::from(x) * 25., f64::from(y) * 25.),
                    MouseScrollDelta::PixelDelta(p) => {
                        let p = p.to_logical::<f64>(scale);
                        (p.x, p.y)
                    }
                };
                let ((x, y), bits) = (self.input.at, self.input.bits());
                self.script(format!("ui.wheel({x},{y},{},{},{bits})", -dx, -dy));
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } if !is_synthetic || event.state == ElementState::Released => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                let down = event.state == ElementState::Pressed;
                if down && self.composing {
                    return;
                }
                let name = key_name(&event.logical_key);
                self.script(
                    self.input
                        .key(&format!("{code:?}"), &name, down, event.repeat),
                );
                let plain =
                    !self.input.modifiers.super_key() && !self.input.modifiers.control_key();
                if down
                    && self.typing
                    && plain
                    && let Some(text) = event.text.filter(|t| !t.chars().any(char::is_control))
                {
                    self.script(format!("ui.text({})", quoted(&text)));
                }
            }
            WindowEvent::Ime(Ime::Preedit(text, _)) => {
                self.composing = !text.is_empty();
                self.script(format!("ui.compose({})", quoted(&text)))
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                self.composing = false;
                self.script(format!("ui.compose('');ui.text({})", quoted(&text)))
            }
            _ => (),
        }
    }
}

/// `--live` opens the web scene and interface in a window.
/// `--live --play file.txt` replays the file off screen instead, see
/// [`replay`]. Further options: `--size WxH`, `--query text`, `--mute`,
/// `--insets t,r,b,l` (a touch screen with
/// these safe areas), `--prefs json` (for this run only), `--wall ms` (time of day) and, with
/// a replay, `--sound file.wav` to keep what would be heard.
pub fn command(args: &[String]) -> Option<Result<(), String>> {
    (args.first()? == "--live").then(|| options(&args[1..]))
}

/// Whether the files of the web scene are installed. Without them the
/// window falls back to the native scenery.
pub fn available() -> bool {
    let data = crate::data_path("");
    data.parent().is_some_and(|public| {
        ["materials", "art/seoul", "data/service"]
            .iter()
            .all(|d| public.join(d).is_dir())
            && public.join("data/seoul.json").is_file()
    })
}

/// The ordinary window of the application.
pub fn open(muted: bool, start: Option<Start>) -> Result<(), String> {
    let data = crate::data_path("");
    let public = data.parent().ok_or("자료 폴더를 찾지 못했습니다.")?;
    let mut setup = Setup::new(public, super::trip::settings());
    if muted {
        setup = setup.prefer(r#"{"muted":true}"#);
    }
    launch(setup, (1280, 720), muted, start)
}

fn options(args: &[String]) -> Result<(), String> {
    // The ordinary window would open the native scenery instead. A package
    // check has to notice that its files are incomplete.
    if !available() {
        return Err("웹 장면 자료가 빠져 있습니다(materials, art/seoul, data).".into());
    }
    let data = crate::data_path("");
    let public = data
        .parent()
        .ok_or("자료 폴더를 찾지 못했습니다.")?;
    let mut setup = Setup::new(public, super::trip::settings());
    let mut size = (1280, 720);
    let mut scale = 1.;
    let mut play = None;
    let mut silent = false;
    let mut sound = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--mute" {
            setup = setup.prefer(r#"{"muted":true}"#);
            silent = true;
            continue;
        }
        let value = rest.next().ok_or_else(|| format!("{arg} 값이 필요합니다."))?;
        match arg.as_str() {
            "--play" => play = Some(PathBuf::from(value)),
            "--sound" => sound = Some(PathBuf::from(value)),
            "--query" => setup.query.clone_from(value),
            "--prefs" => setup = setup.prefer(value),
            "--wall" => setup.wall = value.parse().map_err(|_| "--wall 밀리초")?,
            "--insets" => {
                let list: Vec<f32> = value.split(',').filter_map(|v| v.parse().ok()).collect();
                setup.touch = Some(list.try_into().map_err(|_| "--insets 위,오른쪽,아래,왼쪽")?);
            }
            "--size" => {
                size = value
                    .split_once('x')
                    .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
                    .filter(|(w, h)| (64..=8192).contains(w) && (64..=8192).contains(h))
                    .ok_or("--size 1440x810")?
            }
            "--scale" => {
                scale = value
                    .parse()
                    .ok()
                    .filter(|v| (1. ..=3.).contains(v))
                    .ok_or("--scale 1..3")?
            }
            _ => return Err(format!("--live와 함께 쓸 수 없는 옵션 {arg}")),
        }
    }
    match play {
        Some(file) => {
            let script =
                std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            // A replay never touches the saved preferences.
            if setup.stored.is_none() {
                setup = setup.prefer("{}");
            }
            replay(setup, size, scale, &script, sound.as_deref())
        }
        None if sound.is_some() => Err("--sound는 --play와 함께 쓰세요.".into()),
        None => launch(setup, size, silent, None),
    }
}

/// Open the window. Returns when it is closed.
pub fn launch(
    setup: Setup,
    size: (u32, u32),
    silent: bool,
    start: Option<Start>,
) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut live = Live {
        start,
        fullscreen: false,
        setup: Some((setup, size)),
        worker: None,
        stage: None,
        sound: (!silent).then(Sound::new),
        window: None,
        input: Input::default(),
        previous: Instant::now(),
        cursor: "default".into(),
        typing: false,
        composing: false,
        error: None,
    };
    event_loop.run_app(&mut live).map_err(|e| e.to_string())?;
    live.error.map_or(Ok(()), Err)
}

/// Replay a script without a window. Each line is one of
///   `run <seconds>`    at 60 frames per second
///   `key <code>`       press and release, `down <code>` / `up <code>`
///   `point <down|move|up> <x> <y>`  the mouse, or a finger with --insets
///   `js <statement>`   anything else, such as a click
///   `until <expression>` for up to ten minutes of page time
///   `print <expression>`, `memory <label>` of this process
///   `shot <file.png>`
///   `mark`             leave the frames so far out of the times at the end
///   `assert <expression>` fails the replay with the line
/// `scale` is the number of pixels per point, 2 on a Retina display.
pub fn replay(
    setup: Setup,
    (width, height): (u32, u32),
    scale: f64,
    script: &str,
    record: Option<&Path>,
) -> Result<(), String> {
    let [width, height] = [width, height].map(|v| (f64::from(v) * scale).round() as u32);
    let mut stage = Stage::new(SurfaceSource::Offscreen, (width, height), setup.public.clone())?;
    let start_wall = setup.wall;
    let mut worker = Worker::spawn(setup, (width, height, scale));
    let mut clock = 0.;
    let mut sound = record.map(|_| Sound::offline());
    let mut times = [Vec::new(), Vec::new(), Vec::new()];
    let mut step = |worker: &mut Worker,
                    stage: &mut Stage,
                    times: &mut [Vec<f64>; 3]|
     -> Result<(), String> {
        clock += 1. / 60.;
        worker.advance(1. / 60., start_wall + clock * 1000.);
        let update = worker.wait()?;
        stage.apply(&update);
        if let Some(sound) = &mut sound {
            sound.play(&update.sounds, &update.tunes);
            for call in sound.replies() {
                worker.script(call);
            }
            sound.advance(1. / 60.);
        }
        times[0].push(update.spent);
        // River reflections and cab monitors come in some packets only, and
        // a skipped one would stay stale. Draw each as the window does.
        if stage.shown && stage.stale {
            let (start, known) = (Instant::now(), stage.scene.gpu.pipelines());
            stage.scene.render([stage.size.0, stage.size.1]);
            times[1].push(start.elapsed().as_secs_f64() * 1000.);
            stage.scene.wait();
            let spent = start.elapsed().as_secs_f64() * 1000.;
            times[2].push(spent);
            if spent > 50. {
                let new = stage.scene.gpu.pipelines() - known;
                println!("느린 화면 {clock:.2}초 {spent:.0} ms, 새 파이프라인 {new}");
            }
            stage.stale = false;
        }
        Ok(())
    };
    for line in script.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let input = Input::default();
        match word {
            "run" => {
                let seconds: f64 = rest.parse().map_err(|_| format!("run 초: {line}"))?;
                for _ in 0..(seconds * 60.).round().max(1.) as usize {
                    step(&mut worker, &mut stage, &mut times)?;
                }
            }
            "key" | "down" | "up" => {
                if word != "up" {
                    worker.script(input.key(rest, "", true, false));
                }
                if word != "down" {
                    worker.script(input.key(rest, "", false, false));
                }
                step(&mut worker, &mut stage, &mut times)?;
            }
            "point" => {
                let mut parts = rest.split_whitespace();
                let event = match parts.next() {
                    Some("down") => "pointerdown",
                    Some("move") => "pointermove",
                    Some("up") => "pointerup",
                    _ => return Err(format!("point down|move|up x y: {line}")),
                };
                let at: Vec<f64> = parts.filter_map(|v| v.parse().ok()).collect();
                let [x, y] = at[..] else {
                    return Err(format!("point down|move|up x y: {line}"));
                };
                worker.send(Input { at: (x, y), buttons: u8::from(event != "pointerup"), ..input }.pointer(event));
                step(&mut worker, &mut stage, &mut times)?;
            }
            "js" => {
                worker.script(rest);
                step(&mut worker, &mut stage, &mut times)?;
            }
            "until" => {
                let mut frames = 0;
                while worker.ask(&format!("!!({rest})"))? != "true" {
                    frames += 1;
                    if frames > 60 * 600 {
                        return Err(format!("조건이 이루어지지 않음: {rest}"));
                    }
                    step(&mut worker, &mut stage, &mut times)?;
                }
            }
            "shot" => {
                // One more frame so that the page shows its latest state.
                step(&mut worker, &mut stage, &mut times)?;
                stage.save(Path::new(rest))?;
            }
            "mark" => times.iter_mut().for_each(Vec::clear),
            "assert" => {
                if worker.ask(&format!("!!({rest})"))? != "true" {
                    return Err(format!("확인 실패: {rest}"));
                }
            }
            "memory" => println!("메모리 {rest}: {:.0} MB", resident()),
            "print" => println!("{rest} = {}", worker.ask(rest)?),
            _ => return Err(format!("알 수 없는 명령: {line}")),
        }
    }
    if let (Some(path), Some(sound)) = (record, &sound) {
        std::fs::write(path, sound.wav()).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("Saved {}", path.display());
    }
    for (name, times) in ["작업 스레드", "장면 CPU 기록", "장면 GPU 완료까지"].into_iter().zip(&mut times) {
        report(name, times);
    }
    if stage.failures > 0 {
        return Err(format!("적용하지 못한 장면 묶음 {}개", stage.failures));
    }
    let errors = worker.ask("game.errors.join('\\n')")?;
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!("페이지 오류\n{errors}"))
    }
}

fn report(name: &str, times: &mut [f64]) {
    if times.is_empty() {
        return;
    }
    let slow = times.iter().filter(|t| **t > 50.).count();
    times.sort_by(f64::total_cmp);
    let at = |q: f64| times[((times.len() - 1) as f64 * q) as usize];
    println!(
        "{name} {}프레임 ms: 중앙 {:.2}  95% {:.2}  99% {:.2}  최대 {:.2}  50 ms 초과 {slow}",
        times.len(),
        at(0.5),
        at(0.95),
        at(0.99),
        at(1.)
    );
}

/// Resident size of this process in MB, as ps counts it.
fn resident() -> f64 {
    let id = std::process::id().to_string();
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &id])
        .output();
    out.ok()
        .and_then(|o| String::from_utf8(o.stdout).ok()?.trim().parse::<f64>().ok())
        .map_or(0., |kb| kb / 1024.)
}
