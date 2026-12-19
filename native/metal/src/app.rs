use crate::{Drive, Route, View, hud, render::Renderer};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition},
    event::{
        DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, StartCause, WindowEvent,
    },
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Window, WindowId},
};

include!(concat!(env!("OUT_DIR"), "/controller.rs"));
mod host;
#[cfg(feature = "web-oracle")]
pub(crate) mod live;
/// The game inside an iOS view.
#[cfg(any(target_os = "ios", test))]
#[path = "host/ios_app.rs"]
mod ios_app;
mod map;
#[cfg(any(target_os = "macos", feature = "web-oracle"))]
mod measure;
#[cfg(target_os = "macos")]
pub(crate) mod native;
mod navigation;
mod screen;
mod trip;
pub(crate) use host::{Frame, Host};
pub(crate) use map::{MapSession, open_map};

struct Game {
    routes: Arc<Vec<Route>>,
    key: usize,
    selection: (usize, usize),
    startup: bool,
    drive: Drive,
    sampled_traction: bool,
    left: bool,
    right: bool,
    up: bool,
    down: bool,
    shift: bool,
    movement: std::collections::HashSet<KeyCode>,
    hold: Option<(KeyCode, f64)>,
    modifiers: crate::sim::page::Modifiers,
    /// Absent for fixed replays (--frames) and when the engine failed.
    link: Option<trip::Link>,
}

impl Game {
    fn new(
        routes: Arc<Vec<Route>>,
        key: usize,
        index: usize,
        drive: Drive,
        sampled_traction: bool,
        startup: bool,
    ) -> Self {
        Self {
            routes,
            key,
            selection: (key, index),
            startup,
            drive,
            sampled_traction,
            left: false,
            right: false,
            up: false,
            down: false,
            shift: false,
            movement: Default::default(),
            hold: None,
            modifiers: Default::default(),
            link: None,
        }
    }
    fn nearest(&self, key: usize, d: f64) -> usize {
        self.routes[key].nearest_departure(d)
    }
    fn station(&mut self, i: usize) {
        let stops = &self.routes[self.selection.0].stops;
        if i < stops.len() - 1 && stops[i].serve {
            self.selection.1 = i;
        }
    }
    fn selector(&mut self, k: KeyCode) {
        use KeyCode::*;
        let (key, i) = self.selection;
        let stops = &self.routes[key].stops;
        let digit = [
            Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
            Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8,
            Numpad9,
        ]
        .iter()
        .position(|v| *v == k)
        .map(|n| n % 10);
        if let Some(n) = digit {
            let digits = &mut self.drive.menu_digits;
            let max = match digits.len() {
                0 => 2,
                1 if digits == "2" => 3,
                2 => 5,
                _ => 9,
            };
            if n <= max {
                digits.push((b'0' + n as u8) as char);
            }
            if digits.len() == 4 {
                let time = format!("{}:{}", &digits[..2], &digits[2..]);
                if let Some(minutes) = crate::parse_time(&time) {
                    self.drive.menu_minutes = minutes;
                }
                digits.clear();
            }
            return;
        }
        match k {
            Backspace => {
                self.drive.menu_digits.pop();
            }
            Tab | Escape if !self.startup => self.drive.menu = false,
            KeyY => self.drive.menu_follow = !self.drive.menu_follow,
            KeyH | KeyJ | KeyK | KeyL => {
                self.drive.menu_digits.clear();
                let delta = match k {
                    KeyH => -60,
                    KeyJ => 60,
                    KeyK => -1,
                    _ => 1,
                };
                self.drive.menu_minutes =
                    (i32::from(self.drive.menu_minutes) + delta).rem_euclid(1440) as u16;
            }
            ArrowLeft | ArrowRight => {
                let n = self.routes.len();
                let next = (key + if k == ArrowRight { 2 } else { n - 2 }) % n;
                let d = self.routes[next].stops[self.routes[next].default_stop].d;
                self.selection = (next, self.nearest(next, d as f64));
            }
            ArrowUp | ArrowDown => {
                let n = stops.len() - 1;
                for j in 1..=n {
                    let next = if k == ArrowDown {
                        (i + j) % n
                    } else {
                        (i + n - j) % n
                    };
                    if stops[next].serve {
                        self.selection.1 = next;
                        break;
                    }
                }
            }
            KeyV => {
                let next = key ^ 1;
                let opposite = &self.routes[next].stops;
                let index = opposite
                    .iter()
                    .position(|s| s.serve && s.code == stops[i].code)
                    .filter(|i| i + 1 < opposite.len())
                    .unwrap_or(0);
                self.selection = (next, index);
            }
            Enter | NumpadEnter if self.drive.menu_digits.is_empty() => {
                self.startup = false;
                self.key = key;
                self.drive.place(&stops[i]);
                self.depart();
            }
            _ => (),
        }
    }
    fn reset_keys(&mut self) {
        self.movement.clear();
        self.drive.cursor_target = None;
        self.left = false;
        self.right = false;
        self.up = false;
        self.down = false;
        self.hold = None;
    }
    fn keyboard(&mut self, k: KeyCode, pressed: bool, repeat: bool) {
        use KeyCode::*;
        if self.page_key(k, pressed, repeat) {
            return;
        }
        if !pressed {
            self.movement.remove(&k);
            if self.hold.is_some_and(|(owner, _)| owner == k) {
                self.hold = None;
            }
            if k == ArrowUp {
                self.up = false;
            }
            if k == ArrowDown {
                self.down = false;
            }
            if k == ArrowLeft {
                self.left = false;
            }
            if k == ArrowRight {
                self.right = false;
            }
            return;
        }
        if self.drive.map.is_some() {
            self.map_key(k, repeat);
            return;
        }
        if k == KeyG && !repeat && !self.drive.help {
            if !self.drive.menu {
                self.selection = (self.key, self.nearest(self.key, self.drive.position));
            }
            self.reset_keys();
            open_map(
                &mut self.drive,
                &self.routes,
                (!self.startup).then_some(self.key),
                self.selection,
            );
            return;
        }
        if self.drive.menu {
            if !repeat
                || matches!(
                    k,
                    ArrowLeft | ArrowRight | ArrowUp | ArrowDown | KeyH | KeyJ | KeyK | KeyL
                )
            {
                self.selector(k);
            }
            return;
        }
        if repeat && !matches!(k, PageUp | PageDown) {
            return;
        }
        if self.drive.help {
            if matches!(k, Escape | F1) {
                self.drive.help = false;
            }
            return;
        }
        if self.navigate(k) {
            return;
        }
        if k == Tab {
            self.selection = (self.key, self.nearest(self.key, self.drive.position));
            self.drive.menu_digits.clear();
            self.drive.menu_minutes = self.drive.departure;
            self.drive.menu_follow = self.drive.follow;
            self.drive.cursor_target = None;
            self.drive.menu = true;
            self.reset_keys();
            return;
        }
        if matches!(k, F1 | KeyP) {
            self.reset_keys()
        }
        if matches!(
            k,
            KeyF | KeyN
                | KeyB
                | Digit1
                | Numpad1
                | Slash
                | KeyD
                | Space
                | KeyX
                | BracketLeft
                | Backslash
                | BracketRight
        ) || (!self.shift && matches!(k, ArrowUp | ArrowDown))
        {
            self.hold = None;
        }
        let d = &mut self.drive;
        if let Some(next) = next_notch(
            k,
            self.routes[self.key].twin,
            if d.ato.is_some() { 0 } else { d.notch },
        ) {
            // A traction key pressed before clearance must be released and
            // pressed again. Never turn a rejected input into a delayed start.
            if matches!(k, KeyW | KeyZ) && !d.traction_ready() {
                self.hold = None;
                return;
            }
            d.power(next);
            self.hold = Some((k, 0.310));
            return;
        }
        match k {
            Digit1 | Numpad1 | KeyB | Slash => d.power(-9),
            KeyN => d.power(0),
            KeyF => d.dispatch(&self.routes[self.key]),
            KeyR => {
                d.view(d.view);
                d.height = 0.;
            }
            ArrowUp if self.shift => self.up = true,
            ArrowDown if self.shift => self.down = true,
            BracketLeft => d.set_direction(1),
            Backslash => d.set_direction(0),
            BracketRight => d.set_direction(-1),
            ArrowUp => d.direction(false),
            ArrowDown => d.direction(true),
            ArrowLeft => self.left = true,
            ArrowRight => self.right = true,
            F1 => d.help = true,
            F3 => d.fps = if d.fps.is_some() { None } else { Some(0.) },
            KeyP => d.paused = !d.paused,
            KeyH => d.hud = !d.hud,
            KeyL => d.shift_lighting(),
            KeyY => {
                d.follow = !d.follow;
                d.cursor_target = None;
            }
            KeyM => d.muted = !d.muted,
            KeyT => self.sampled_traction = !self.sampled_traction,
            KeyU => d.lights = !d.lights,
            KeyO => d.fog_lights = !d.fog_lights,
            KeyX => d.toggle_door_mode(&self.routes[self.key]),
            KeyD | Space => d.toggle_doors(&self.routes[self.key]),
            PageUp => d.move_eye(0.025, self.shift),
            PageDown => d.move_eye(-0.025, self.shift),
            _ => (),
        }
    }
    fn wants_flight_pointer(&self) -> bool {
        let d = &self.drive;
        self.link.is_none()
            && d.flight_speed().is_some()
            && !d.menu
            && !d.help
            && d.pause_menu.is_none()
    }

    fn continuous(&self) -> bool {
        let d = &self.drive;
        if d.menu || d.help || d.pause_menu.is_some() {
            return false;
        }
        // Platforms, announcements and the sound mixer also need the page
        // while the train stands.
        if self.link.is_some() {
            return self.page_running();
        }
        self.left
            || !self.movement.is_empty()
            || self.right
            || self.up
            || self.down
            || d.cursor_target.is_some()
            || self.hold.is_some()
            || d.fps.is_some()
            || (!d.paused
                && (d.buzzer > 0.
                    || d.instruments.settling(d.notch, d.speed)
                    || d.dwell > 0.
                    || (!d.doors && (d.speed > 0. || d.notch > 0 || d.ato.is_some()))))
    }
    fn tick(&mut self, dt: f64) {
        if self.link.is_some() {
            self.tick_page(dt);
            return;
        }
        if self.drive.pause_menu.is_some() {
            return;
        }
        if !self.movement.is_empty() {
            self.move_camera(dt as f32);
        }
        let d = &mut self.drive;
        if !d.menu && !d.help {
            if !d.traction_ready() && matches!(self.hold, Some((KeyCode::KeyW | KeyCode::KeyZ, _)))
            {
                self.hold = None;
            }
            if let Some((k, remaining)) = &mut self.hold {
                *remaining -= dt;
                while *remaining <= 0. {
                    if let Some(n) = next_notch(
                        *k,
                        self.routes[self.key].twin,
                        if d.ato.is_some() { 0 } else { d.notch },
                    ) {
                        d.power(n);
                    }
                    *remaining += 0.135;
                }
            }
            d.look(
                (self.right as i32 - self.left as i32) as f32 * dt as f32 * 1.25,
                (self.up as i32 - self.down as i32) as f32 * dt as f32,
            );
            d.follow_step(dt);
            d.advance(&self.routes[self.key], dt);
        }
    }
    fn click(&mut self, x: f64, y: f64) {
        if !self.drive.menu {
            if !self.drive.help
                && self.drive.pause_menu.is_some()
                && let Some(action) = hud::pause_hit(x, y)
            {
                if self.link.is_some() {
                    self.page_action(action);
                } else {
                    self.pause_action(action);
                }
            }
            return;
        }
        if hud::map_button(x, y) {
            self.keyboard(KeyCode::KeyG, true, false);
            return;
        }
        if (244.0..675.).contains(&x) && (529.0..595.).contains(&y) {
            self.selector(KeyCode::Enter);
        } else if (698.0..1033.).contains(&x) {
            let offset =
                ((y - hud::STATION_CENTER as f64) / hud::STATION_STEP as f64).round() as i32;
            let index = self.selection.1 as i32 + offset;
            let center = (hud::STATION_CENTER + offset * hud::STATION_STEP) as f64;
            if (-4..=4).contains(&offset)
                && index >= 0
                && (center - 19.0..center + 19.).contains(&y)
            {
                self.station(index as usize)
            }
        } else if (464.0..672.).contains(&x) && (348.0..386.).contains(&y) && (x - 464.) % 52. < 48.
        {
            self.selector(
                [KeyCode::KeyH, KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL]
                    [((x - 464.) / 52.) as usize],
            );
        } else if (244.0..672.).contains(&x) && (397.0..435.).contains(&y) {
            self.selector(KeyCode::KeyY);
        } else if (298.0..340.).contains(&y)
            && let Some(i) = hud::ROUTE_BUTTONS
                .iter()
                .position(|&(left, right)| (left as f64..right as f64).contains(&x))
        {
            self.selector([KeyCode::ArrowLeft, KeyCode::ArrowRight, KeyCode::KeyV][i]);
        }
    }
}

struct FrameRun {
    limit: u64,
    count: u64,
    previous_redraw: Option<Instant>,
    intervals: Vec<Duration>,
}

impl FrameRun {
    const WARMUP: u64 = 10;

    fn new(limit: u64) -> Self {
        Self {
            limit,
            count: 0,
            previous_redraw: None,
            intervals: Vec::new(),
        }
    }

    // Redraw starts include event-loop waits. The simulation clock can be
    // reset by input events and its step is capped, so keep a separate baseline.
    fn record(&mut self, now: Instant) {
        if let Some(previous) = self.previous_redraw.replace(now)
            && self.count > Self::WARMUP
        {
            self.intervals.push(now.duration_since(previous));
        }
        self.count += 1;
    }

    fn percentiles(&mut self) -> Option<(Duration, Duration)> {
        let n = self.intervals.len();
        if n == 0 {
            return None;
        }
        self.intervals.sort_unstable();
        let nearest_rank = |p: usize| self.intervals[(p * n).div_ceil(100) - 1];
        Some((nearest_rank(50), nearest_rank(95)))
    }

    fn report(&mut self) {
        let label = "Frame intervals (redraw start to start, not GPU time)";
        if let Some((p50, p95)) = self.percentiles() {
            println!(
                "{label}: samples={} warmup={} p50={:.2}ms p95={:.2}ms",
                self.intervals.len(),
                Self::WARMUP,
                p50.as_secs_f64() * 1000.,
                p95.as_secs_f64() * 1000.
            );
        } else {
            println!(
                "{label}: samples=0 (need at least {} frames)",
                Self::WARMUP + 2
            );
        }
    }
}

const TITLE: &str = "서울 지하철 시뮬레이터  ·  Metal";

fn initial_size(screen: LogicalSize<f64>) -> LogicalSize<f64> {
    // Leave space for the menu bar, Dock and title bar on smaller displays.
    let scale = (screen.width / 1280.).min(screen.height / 720.) * 0.9;
    let scale = scale.clamp(800. / 1280., 1.);
    LogicalSize::new(1280. * scale, 720. * scale)
}

struct App {
    game: Game,
    audio: Option<crate::audio::Audio>,
    last_traction: Option<(usize, bool, bool)>,
    pa: Option<crate::announcement::Announcement>,
    renderer: Option<Renderer>,
    window: Option<Arc<Window>>,
    previous: Instant,
    frame_run: Option<FrameRun>,
    fps_start: Instant,
    fps_count: u32,
    mouse: PhysicalPosition<f64>,
    drag: bool,
    focused: bool,
    pointer: Pointer,
}

#[derive(Default, PartialEq)]
enum Pointer {
    #[default]
    Visible,
    Locked,
    Recenter,
    Unconfined,
}

impl App {
    fn sync_pointer(&mut self) {
        let Some(window) = &self.window else { return };
        let wanted = self.focused && self.game.wants_flight_pointer() && window.has_focus();
        if !wanted {
            if self.pointer == Pointer::Locked {
                let _ = window.set_cursor_grab(CursorGrabMode::None);
            }
            if self.pointer != Pointer::Visible {
                window.set_cursor_visible(true);
                self.pointer = Pointer::Visible;
            }
        } else if self.pointer == Pointer::Visible {
            self.drag = false;
            // macOS associates the mouse with the cursor again when warping.
            // Centre first, then lock and consume only raw device deltas.
            let size = window.inner_size();
            let centre = PhysicalPosition::new(size.width as f64 / 2., size.height as f64 / 2.);
            let centered = window.set_cursor_position(centre).is_ok();
            if centered {
                self.mouse = centre;
            }
            self.pointer = if window.set_cursor_grab(CursorGrabMode::Locked).is_ok() {
                Pointer::Locked
            } else if centered {
                Pointer::Recenter
            } else {
                Pointer::Unconfined
            };
            window.set_cursor_visible(self.pointer == Pointer::Unconfined);
        }
    }
}

impl ApplicationHandler for App {
    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.focused = false;
        self.sync_pointer();
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if self.pointer == Pointer::Locked
            && let DeviceEvent::MouseMotion { delta: (x, y) } = event
            && let Some(window) = &self.window
            && window.has_focus()
        {
            self.game.drive.look(x as f32 * 0.004, -y as f32 * 0.004);
            window.request_redraw();
        }
    }
    fn new_events(&mut self, el: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. })
            && let Some(w) = &self.window
        {
            el.set_control_flow(ControlFlow::Wait);
            w.request_redraw();
        }
    }
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let size = el
            .primary_monitor()
            .map_or(LogicalSize::new(1280., 720.), |monitor| {
                initial_size(monitor.size().to_logical(monitor.scale_factor()))
            });
        let attrs = Window::default_attributes()
            .with_title(TITLE)
            .with_inner_size(size)
            .with_min_inner_size(LogicalSize::new(800., 450.));
        let window = Arc::new(el.create_window(attrs).expect("macOS window"));
        let size = window.inner_size();
        let renderer = Renderer::new(Some(window.clone()), size.width, size.height);
        self.renderer = Some(renderer);
        self.game.page_resize(size, window.scale_factor());
        window.request_redraw();
        self.window = Some(window);
        self.previous = Instant::now();
        self.fps_start = self.previous;
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(window) = &self.window else { return };
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };
        let g = &mut self.game;
        if matches!(
            &event,
            WindowEvent::KeyboardInput { .. }
                | WindowEvent::MouseInput { .. }
                | WindowEvent::MouseWheel { .. }
                | WindowEvent::PinchGesture { .. }
                | WindowEvent::Resized(_)
                | WindowEvent::ScaleFactorChanged { .. }
                | WindowEvent::Occluded(false)
                | WindowEvent::Focused(_)
        ) || ((self.drag
            || g.map_dragging()
            || g.drive.follow
                && !g.drive.menu
                && !g.drive.help
                && g.drive.pause_menu.is_none()
                && self.pointer == Pointer::Visible)
            && matches!(&event, WindowEvent::CursorMoved { .. }))
        {
            if !g.continuous() {
                let now = Instant::now();
                g.drive
                    .clock_step(now.duration_since(self.previous).as_secs_f64());
                self.previous = now;
            }
            renderer.invalidate_ui();
            window.request_redraw();
        }
        if g.drive.map.is_some() && g.map_pointer(&event, window.inner_size(), self.mouse) {
            self.drag = false;
            self.sync_pointer();
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                self.focused = false;
                el.exit();
            }
            WindowEvent::Resized(size) => {
                renderer.resize(size.width, size.height, window.scale_factor());
                g.page_resize(size, window.scale_factor());
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                let size = window.inner_size();
                renderer.resize(size.width, size.height, scale_factor);
                g.page_resize(size, scale_factor);
            }
            WindowEvent::Occluded(hidden) => g.page_visible(!hidden),
            WindowEvent::Focused(true) => self.focused = true,
            WindowEvent::Focused(false) => {
                g.reset_keys();
                // macOS winit queues Focused(false) before the first real
                // focus event. Only pause when leaving an active window.
                if let Some(link) = &g.link {
                    link.page.blur();
                }
                if self.focused
                    && g.link.is_none()
                    && !g.drive.menu
                    && !g.drive.help
                    && g.drive.flight_speed().is_some()
                {
                    g.open_pause();
                }
                self.focused = false;
                g.shift = false;
                self.drag = false;
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                g.shift = modifiers.state().shift_key();
                g.modifiers = trip::modifiers(modifiers.state());
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let elapsed = now.duration_since(self.previous).as_secs_f64();
                self.previous = now;
                // The page integrates long frames itself and pauses after 2 s.
                let dt = if g.link.is_some() {
                    elapsed
                } else {
                    elapsed.min(0.1)
                };
                if !g.continuous() {
                    g.drive.clock_step(elapsed - dt);
                }
                g.tick(dt);
                // With a page, trip.rs plays what the web game sends.
                if self.frame_run.is_none() && !g.startup && g.link.is_none() {
                    let traction = (g.key, g.sampled_traction, g.drive.muted);
                    if self.last_traction != Some(traction) {
                        self.last_traction = Some(traction);
                        let status = if g.drive.muted {
                            if g.sampled_traction {
                                "ON 설정 · 음소거"
                            } else {
                                "OFF · 음소거"
                            }
                        } else {
                            let audio = self.audio.get_or_insert_with(crate::audio::Audio::new);
                            let enabled = audio.set_sampled(g.sampled_traction);
                            if !g.sampled_traction {
                                "OFF · 합성음"
                            } else if enabled && audio.supports_samples(&g.routes[g.key].code) {
                                "ON"
                            } else {
                                "ON 설정 · 샘플 없음 · 합성음"
                            }
                        };
                        window.set_title(&format!("{TITLE}  ·  [T] 구동음 샘플 {status}"));
                    }
                    if g.drive.muted {
                        self.audio = None;
                        self.pa = None;
                    } else {
                        self.pa
                            .get_or_insert_with(crate::announcement::Announcement::new)
                            .update(&g.drive, &g.routes[g.key]);
                        if let Some(audio) = &mut self.audio {
                            audio.update(&g.drive, &g.routes[g.key]);
                        }
                    }
                }
                self.fps_count += 1;
                let span = now.duration_since(self.fps_start).as_secs_f32();
                if span >= 0.5 {
                    if let Some(fps) = &mut g.drive.fps {
                        *fps = self.fps_count as f32 / span;
                    }
                    self.fps_count = 0;
                    self.fps_start = now;
                }
                let again = g.continuous() || self.frame_run.is_some();
                if !again {
                    renderer.invalidate_ui();
                }
                renderer.draw(&g.routes, g.key, &g.drive, g.selection, None, Some(window));
                if let Some(run) = &mut self.frame_run {
                    run.record(now);
                    if run.count >= run.limit {
                        run.report();
                        println!(
                            "Metal {} frames  {:.2}m  {:.1} km/h",
                            run.count,
                            g.drive.position,
                            g.drive.speed * 3.6
                        );
                        el.exit();
                        return;
                    }
                }
                if again {
                    el.set_control_flow(ControlFlow::Wait);
                    window.request_redraw();
                } else if !g.drive.menu && !g.drive.help && !g.drive.paused {
                    // Keep subtle head motion visible at a standstill without
                    // running the display at full rate while idle.
                    let mut until = 1. - g.drive.clock.fract();
                    if renderer.has_waiting_passengers() && window.has_focus() {
                        until = until.min(1. / 15.);
                    }
                    el.set_control_flow(ControlFlow::WaitUntil(
                        now + Duration::from_secs_f64(until),
                    ));
                } else {
                    el.set_control_flow(ControlFlow::Wait);
                }
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } if !is_synthetic || event.state == ElementState::Released => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    g.keyboard(code, event.state == ElementState::Pressed, event.repeat);
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                let menu = g.drive.menu || g.drive.pause_menu.is_some();
                self.drag = state == ElementState::Pressed
                    && !menu
                    && !g.drive.help
                    && self.pointer == Pointer::Visible;
                if !menu && !g.drive.help {
                    let at = self.mouse.to_logical::<f64>(window.scale_factor());
                    let pressed = state == ElementState::Pressed;
                    let event = if pressed { "pointerdown" } else { "pointerup" };
                    g.page_pointer(event, at.x, at.y, pressed);
                }
                if state == ElementState::Pressed && menu {
                    let size = window.inner_size();
                    let (x, y) = hud::menu_point(
                        size.width,
                        size.height,
                        window.scale_factor(),
                        self.mouse.x,
                        self.mouse.y,
                    );
                    g.click(x, y);
                }
            }
            WindowEvent::CursorLeft { .. } => {
                g.drive.cursor_target = None;
                g.page_pointer("pointerleave", 0., 0., false);
                self.drag = false;
            }
            WindowEvent::CursorMoved { position, .. } => {
                if self.pointer == Pointer::Locked {
                    return;
                }
                if g.link.is_some() {
                    self.mouse = position;
                    let at = position.to_logical::<f64>(window.scale_factor());
                    if !g.drive.menu && !g.drive.help {
                        g.page_pointer("pointermove", at.x, at.y, self.drag);
                    }
                    return;
                }
                if matches!(self.pointer, Pointer::Recenter | Pointer::Unconfined) {
                    let scale = 0.004 / window.scale_factor() as f32;
                    let dx = position.x - self.mouse.x;
                    let dy = position.y - self.mouse.y;
                    if dx.abs() + dy.abs() >= 1. {
                        g.drive.look(dx as f32 * scale, -dy as f32 * scale);
                        window.request_redraw();
                        if self.pointer == Pointer::Recenter {
                            if window.set_cursor_position(self.mouse).is_ok() {
                                return;
                            }
                            self.pointer = Pointer::Unconfined;
                            window.set_cursor_visible(true);
                        }
                    }
                } else if g.drive.follow && !self.drag {
                    let size = window.inner_size();
                    g.drive.aim(
                        2. * position.x as f32 / size.width.max(1) as f32 - 1.,
                        1. - 2. * position.y as f32 / size.height.max(1) as f32,
                    );
                } else if self.drag
                    && !g.drive.menu
                    && !g.drive.help
                    && g.drive.pause_menu.is_none()
                {
                    let scale = g.drive.fov.min(65.).to_radians()
                        / window.inner_size().height.max(1) as f32;
                    g.drive.look(
                        (position.x - self.mouse.x) as f32 * scale,
                        (self.mouse.y - position.y) as f32 * scale,
                    );
                }
                self.mouse = position;
            }
            // Wheel down is positive in the browser and negative here.
            WindowEvent::MouseWheel { delta, .. }
                if g.link.is_some() && !g.drive.menu && !g.drive.help =>
            {
                let scale = window.scale_factor();
                let at = self.mouse.to_logical::<f64>(scale);
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (f64::from(x) * 25., f64::from(y) * 25.),
                    MouseScrollDelta::PixelDelta(p) => {
                        let p = p.to_logical::<f64>(scale);
                        (p.x, p.y)
                    }
                };
                g.page_wheel(at.x, at.y, -dx, -dy);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let step = match delta {
                    MouseScrollDelta::LineDelta(_, dy) => dy,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 38.,
                };
                if g.drive.menu {
                    if step.abs() > 0.15 {
                        g.selector(if step > 0. {
                            KeyCode::ArrowUp
                        } else {
                            KeyCode::ArrowDown
                        });
                    }
                } else if !g.drive.help && g.drive.pause_menu.is_none() {
                    if g.drive.flight_speed().is_some() {
                        g.drive.change_speed(step);
                    } else if g.shift && g.drive.view == View::Cab {
                        g.drive.move_eye(step * 0.025, false);
                    } else {
                        g.drive.fov = (g.drive.fov - step * 2.5).clamp(24., 112.);
                    }
                }
            }
            _ => (),
        }
        self.sync_pointer();
    }
}

pub fn launch(
    routes: Arc<Vec<Route>>,
    key: usize,
    index: usize,
    drive: Drive,
    frames: Option<u64>,
    sampled_traction: bool,
    startup: bool,
) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    // A start inside a run (--speed, --ato, --offset) and a counted replay
    // have no counterpart on the page.
    let fixed = frames.is_some()
        || drive.speed != 0.
        || drive.notch != 0
        || drive.ato.is_some()
        || drive.nearby(&routes[key]).is_none();
    let opening = drive.camera_index();
    let mut game = Game::new(routes, key, index, drive, sampled_traction, startup);
    if !fixed {
        game.connect();
        if !startup {
            game.depart();
            game.page_view(opening);
        }
    }
    let now = Instant::now();
    let mut app = App {
        audio: None,
        last_traction: None,
        pa: None,
        game,
        renderer: None,
        window: None,
        previous: now,
        frame_run: frames.map(FrameRun::new),
        fps_start: now,
        fps_count: 0,
        mouse: PhysicalPosition::default(),
        drag: false,
        focused: false,
        pointer: Pointer::Visible,
    };
    event_loop.run_app(&mut app).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    use std::sync::OnceLock;

    #[test]
    fn frame_run_skips_warmup_and_keeps_uncapped_intervals() {
        let mut run = FrameRun::new(12);
        let start = Instant::now();
        for i in 0..=10 {
            run.record(start + Duration::from_secs(i));
        }
        assert_eq!(run.percentiles(), None);
        run.record(start + Duration::from_millis(10_250));
        let stall = Duration::from_millis(250);
        assert_eq!(run.percentiles(), Some((stall, stall)));
        assert_eq!(run.count, run.limit);
    }

    #[test]
    fn frame_run_uses_nearest_rank_for_unsorted_samples() {
        let mut run = FrameRun::new(31);
        let mut now = Instant::now();
        run.record(now);
        for ms in (1..=30).rev() {
            now += Duration::from_millis(ms);
            run.record(now);
        }
        assert_eq!(run.intervals.len(), 20);
        assert_eq!(
            run.percentiles(),
            Some((Duration::from_millis(10), Duration::from_millis(19)))
        );
    }

    fn session(code: &str) -> Game {
        static DB: OnceLock<Arc<Vec<Route>>> = OnceLock::new();
        let routes = DB.get_or_init(|| Arc::new(Route::catalog())).clone();
        let key = routes.iter().position(|r| r.code == code).unwrap();
        let index = routes[key].default_stop;
        let mut drive = Drive::new(&routes[key].stops[index]);
        drive.advance(&routes[key], 0.8);
        Game {
            routes,
            key,
            selection: (key, index),
            startup: false,
            drive,
            sampled_traction: true,
            left: false,
            right: false,
            up: false,
            down: false,
            shift: false,
            movement: Default::default(),
            hold: None,
            modifiers: Default::default(),
            link: None,
        }
    }

    fn tap(game: &mut Game, k: KeyCode) {
        game.keyboard(k, true, false);
        game.keyboard(k, false, false);
    }

    #[test]
    fn map_can_pick_a_different_station_on_the_fitted_route() {
        let mut g = session("K5M");
        tap(&mut g, Tab);
        tap(&mut g, KeyG);
        let map = g.drive.map.as_ref().unwrap();
        let mut view = map.view;
        let candidate = g.selection.1 + 1;
        view.locate(map.data, g.key, candidate);
        let hit = hud::route_map::hit(&g.routes, map.data, &view, 640., 367.);
        assert_eq!(hit, Some((g.key, candidate)));
        view.reset(map.data);
        assert_eq!(view.selected, candidate);
    }

    #[test]
    fn map_startup_only_enters_service_on_confirmation() {
        let mut g = session("K5M");
        g.startup = true;
        g.drive.menu = true;
        tap(&mut g, KeyG);
        assert!(g.drive.map.as_ref().unwrap().train.is_none());
        tap(&mut g, Escape);
        assert!(g.startup && g.drive.menu);
        tap(&mut g, KeyG);
        tap(&mut g, ArrowDown);
        tap(&mut g, Enter);
        assert!(!g.startup && !g.drive.menu && g.drive.map.is_none());
        assert_eq!(
            g.drive.position,
            g.routes[g.key].stops[g.selection.1].d as f64
        );
    }

    #[test]
    fn map_freezes_and_returns_to_the_same_trip() {
        let mut g = session("K3");
        g.drive.speed = 12.;
        let before = (g.key, g.drive.position, g.drive.clock, g.drive.speed);
        g.keyboard(KeyW, true, false);
        tap(&mut g, KeyG);
        assert!(!g.continuous() && g.hold.is_none());
        tap(&mut g, ArrowRight);
        tap(&mut g, ArrowDown);
        tap(&mut g, KeyV);
        tap(&mut g, KeyB);
        g.tick(10.);
        assert_ne!(g.selection.0, g.key);
        tap(&mut g, Escape);
        assert!(g.drive.map.is_none() && !g.drive.menu);
        assert_eq!(
            before,
            (g.key, g.drive.position, g.drive.clock, g.drive.speed)
        );
        assert_ne!(g.drive.notch, -9);
    }

    #[test]
    fn map_selection_respects_express_stops_and_terminal_direction() {
        let mut g = session("K9X");
        tap(&mut g, Tab);
        g.click(580., 129.);
        let original = g.selection;
        g.pick_station(g.key, 1);
        assert_eq!(g.selection, original);
        let terminal = g.routes[g.key].stops.len() - 1;
        g.pick_station(g.key, terminal);
        assert_eq!(g.selection, (g.key ^ 1, 0));
        tap(&mut g, KeyG);
        assert!(g.drive.menu && g.drive.map.is_none());
        tap(&mut g, KeyG);
        tap(&mut g, Enter);
        assert_eq!(g.key, original.0 ^ 1);
        assert!(g.drive.map.is_none() && !g.drive.menu);
        assert_eq!(g.drive.position, g.routes[g.key].stops[0].d as f64);
    }

    #[test]
    fn map_mouse_uses_letterboxed_hud_and_drag_is_not_a_pick() {
        use winit::{dpi::PhysicalSize, event::DeviceId};
        let mut g = session("K2");
        tap(&mut g, KeyG);
        let size = PhysicalSize::new(2880, 1440);
        let mouse = |x, y| PhysicalPosition::new(160. + x * 2., y * 2.);
        let button = |state| WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: MouseButton::Left,
        };
        let start = mouse(640., 367.);
        let end = mouse(720., 367.);
        let before = g.selection;
        assert!(g.map_pointer(&button(ElementState::Pressed), size, start));
        assert!(g.map_dragging());
        g.map_pointer(
            &WindowEvent::CursorMoved {
                device_id: DeviceId::dummy(),
                position: end,
            },
            size,
            start,
        );
        g.map_pointer(&button(ElementState::Released), size, end);
        assert!(!g.map_dragging());
        assert_eq!(before, g.selection);
        g.map_pointer(&button(ElementState::Pressed), size, mouse(690., 687.));
        assert_ne!(before.0, g.selection.0);
        g.map_pointer(&button(ElementState::Pressed), size, mouse(50., 687.));
        assert!(!g.drive.menu);
    }

    #[test]
    fn sampled_traction_toggles_once_without_muting_other_sounds() {
        let mut g = session("K3");
        g.keyboard(KeyT, true, false);
        g.keyboard(KeyT, true, true);
        assert!(!g.sampled_traction && !g.drive.muted);
        g.keyboard(KeyT, false, false);
        tap(&mut g, KeyM);
        tap(&mut g, KeyT);
        assert!(g.sampled_traction && g.drive.muted);
    }

    #[test]
    fn handles_follow_single_and_twin_layouts() {
        for (code, twin) in [("K3", false), ("Kd", true)] {
            let mut g = session(code);
            assert_eq!(g.routes[g.key].twin, twin);
            tap(&mut g, KeyQ);
            assert_eq!(g.drive.notch, if twin { 0 } else { -1 });
            tap(&mut g, KeyN);
            g.keyboard(KeyZ, true, false);
            assert_eq!(g.drive.notch, 1);
            g.tick(0.3);
            assert_eq!(g.drive.notch, 1);
            g.tick(0.012);
            assert_eq!(g.drive.notch, 2);
            g.tick(0.13);
            assert_eq!(g.drive.notch, 2);
            g.tick(0.01);
            assert_eq!(g.drive.notch, 3);
            g.keyboard(KeyA, true, false);
            g.keyboard(KeyZ, false, false);
            g.tick(1.);
            assert_eq!(g.drive.notch, 0);
            g.keyboard(Period, true, false);
            g.tick(2.);
            assert_eq!(g.drive.notch, -8);
            tap(&mut g, KeyZ);
            assert_eq!(g.drive.notch, if twin { -8 } else { -7 });
            g.keyboard(Comma, true, false);
            g.tick(2.);
            assert_eq!(g.drive.notch, 0);
            tap(&mut g, Slash);
            assert_eq!(g.drive.notch, -9);
            tap(&mut g, KeyN);
            g.keyboard(KeyS, true, false);
            g.tick(2.);
            assert_eq!(g.drive.notch, -8);
            tap(&mut g, KeyB);
            assert_eq!(g.drive.notch, -9);
        }
    }

    #[test]
    fn ato_interlocks_and_manual_override() {
        let mut g = session("K7");
        tap(&mut g, Space);
        tap(&mut g, KeyF);
        assert!(g.drive.ato.is_none());
        tap(&mut g, Space);
        g.tick(0.8);
        tap(&mut g, ArrowDown);
        tap(&mut g, KeyF);
        assert!(g.drive.ato.is_none());
        tap(&mut g, ArrowUp);
        tap(&mut g, KeyF);
        assert!(g.drive.ato.is_some() && g.continuous());
        tap(&mut g, KeyF);
        assert!(g.drive.ato.is_none());
        tap(&mut g, KeyF);
        g.tick(2.);
        assert!(g.drive.speed > 0.);
        tap(&mut g, KeyS);
        assert!(g.drive.ato.is_none());
        assert_eq!(g.drive.notch, -1);
    }

    #[test]
    fn motion_brake_and_doors() {
        let mut g = session("K3");
        let start = g.drive.position;
        tap(&mut g, Space);
        assert!(g.drive.doors);
        g.keyboard(KeyW, true, false);
        g.tick(2.);
        assert_eq!(g.drive.notch, 0);
        assert_eq!(g.drive.position, start);
        tap(&mut g, Space);
        g.tick(0.8);
        g.keyboard(KeyW, true, false);
        g.tick(1.);
        g.tick(14.);
        assert_eq!(g.drive.notch, 5);
        assert!(g.drive.position > start + 50.);
        tap(&mut g, ArrowDown);
        assert!(g.drive.reverser == 1);
        tap(&mut g, Space);
        assert!(!g.drive.doors);
        tap(&mut g, KeyB);
        g.tick(25.);
        assert_eq!(g.drive.speed, 0.);
        let stopped = g.drive.position;
        tap(&mut g, ArrowDown);
        assert_eq!(g.drive.reverser, 1, "braking blocks reversal");
        tap(&mut g, KeyN);
        tap(&mut g, ArrowDown);
        assert_eq!(g.drive.reverser, 0);
        tap(&mut g, KeyZ);
        assert_eq!(g.drive.notch, 0);
        tap(&mut g, ArrowDown);
        assert_eq!(g.drive.reverser, -1);
        g.keyboard(KeyW, true, false);
        g.tick(4.);
        assert!(g.drive.position < stopped);
        assert!(g.drive.speed <= 5. / 3.6);
        tap(&mut g, ArrowUp);
        assert_eq!(
            g.drive.reverser, -1,
            "moving train cannot reverse direction"
        );
        g.tick(200.);
        assert!(
            g.drive.position < start,
            "reverse can pass the station marker"
        );
        assert!(g.drive.speed > 0.);
    }

    #[test]
    fn all_directions_stations_and_cancel() {
        let mut g = session("K9X");
        tap(&mut g, Tab);
        let original = g.key;
        for _ in 0..g.routes.len() / 2 {
            for _ in 0..2 {
                let k = g.selection.0;
                let n = g.routes[k].stops.len();
                for _ in 0..n {
                    let i = g.selection.1;
                    assert!(i + 1 < n && g.routes[k].stops[i].serve);
                    tap(&mut g, ArrowDown);
                }
                tap(&mut g, KeyV);
                assert_eq!(g.selection.0, k ^ 1);
            }
            tap(&mut g, ArrowRight);
        }
        assert_eq!(g.selection.0, original);
        tap(&mut g, ArrowLeft);
        tap(&mut g, Escape);
        assert_eq!(g.key, original);
        tap(&mut g, Tab);
        tap(&mut g, KeyV);
        tap(&mut g, Enter);
        assert_eq!(g.key, original ^ 1);
        assert!(!g.drive.menu);
    }

    #[test]
    fn startup_requires_confirmation_and_mouse_selects_a_real_run() {
        for (w, h, scale) in [
            (800, 450, 1.),
            (1440, 810, 1.),
            (2880, 1620, 2.),
            (2560, 1080, 1.),
        ] {
            let mut g = session("K3");
            g.startup = true;
            g.drive.menu = true;
            let initial = (g.key, g.drive.position, g.drive.clock);
            for key in [Escape, Tab, KeyW, Space] {
                tap(&mut g, key);
            }
            g.tick(20.);
            assert!(g.drive.menu && !g.continuous());
            assert_eq!((g.key, g.drive.position, g.drive.clock), initial);

            // Convert button centers to physical pixels using the uniform scale
            // inferred from the left edge. Also checks vertical centering.
            let cx = f64::from(w) / 2.;
            let cy = f64::from(h) / 2.;
            let pixels = cx / (640. - hud::menu_point(w, h, scale, 0., cy).0);
            let click = |g: &mut Game, x: f64, y: f64| {
                let (x, y) = hud::menu_point(
                    w,
                    h,
                    scale,
                    cx + (x - 640.) * pixels,
                    cy + (y - 360.) * pixels,
                );
                g.click(x, y);
            };
            for gap in [378., 516.] {
                click(&mut g, gap, 319.);
                assert_eq!(g.selection.0, initial.0);
            }
            click(&mut g, 447., 319.);
            assert_ne!(g.selection.0, initial.0);
            click(&mut g, 309., 319.);
            assert_eq!(g.selection.0, initial.0);
            click(&mut g, 598., 319.);
            assert_eq!(g.selection.0, initial.0 ^ 1);
            let previous = g.selection.1;
            click(&mut g, 851., 423.);
            assert_eq!(g.selection.1, previous + 1);
            assert_eq!(g.key, initial.0);
            click(&mut g, 450., 562.);
            assert!(!g.startup && !g.drive.menu);
            assert_eq!(g.key, g.selection.0);
            assert_eq!(
                g.drive.position,
                f64::from(g.routes[g.key].stops[previous + 1].d)
            );
            tap(&mut g, Tab);
            tap(&mut g, Escape);
            assert!(!g.drive.menu);
        }
    }

    #[test]
    fn departure_selection_skips_pass_stops_and_loop_terminals() {
        for (code, next) in [("K9X", "당산"), ("K9", "신목동")] {
            let mut g = session(code);
            tap(&mut g, Tab);
            let stops = &g.routes[g.key].stops;
            g.selection.1 = stops.iter().position(|s| s.name == "염창").unwrap();
            tap(&mut g, ArrowDown);
            assert_eq!(g.routes[g.key].stops[g.selection.1].name, next);
        }
        let mut g = session("K2");
        tap(&mut g, Tab);
        g.selection.1 = 0;
        for _ in 0..2 {
            tap(&mut g, KeyV);
            assert_eq!(g.selection.1, 0);
            assert_eq!(g.routes[g.selection.0].stops[0].name, "시청");
        }
    }

    #[test]
    fn stationary_brake_instruments_settle_then_sleep() {
        let mut g = session("K3");
        tap(&mut g, KeyB);
        assert!(g.continuous());
        for _ in 0..600 {
            if !g.continuous() {
                break;
            }
            g.tick(1. / 60.);
        }
        assert_eq!(g.drive.speed, 0.);
        assert!(!g.continuous());
    }

    #[test]
    fn apgujeong_door_interlock_uses_unrounded_distances() {
        for offset in [-8.5_f64, -1.251, -1.25, 0., 1.25, 1.251, 8.5] {
            for key in [Space, KeyX] {
                let mut g = session("K3");
                let stop = g.routes[g.key]
                    .stops
                    .iter()
                    .find(|s| s.name == "압구정")
                    .unwrap();
                g.drive.position = f64::from(stop.d) + offset;
                let aligned = offset.abs() <= crate::sim::STOP_TOLERANCE;
                assert_eq!(g.drive.nearby(&g.routes[g.key]).is_some(), aligned);
                tap(&mut g, key);
                assert_eq!(g.drive.doors, aligned, "{offset} {key:?}");
            }
        }
    }

    #[test]
    fn idle_and_menu_sleep() {
        let mut g = session("K3");
        assert!(!g.continuous());
        tap(&mut g, KeyW);
        assert!(g.continuous());
        tap(&mut g, KeyP);
        assert!(!g.continuous());
        tap(&mut g, KeyP);
        tap(&mut g, Tab);
        assert!(!g.continuous());
        tap(&mut g, Escape);
        assert!(g.continuous());
        tap(&mut g, KeyN);
        assert!(!g.continuous());
        tap(&mut g, F3);
        assert!(g.continuous());
    }

    #[test]
    fn startup_and_closing_tones_do_not_queue_traction() {
        for key in [KeyW, KeyZ, KeyF] {
            let mut g = session("K7");
            let stop = &g.routes[g.key].stops[g.selection.1];
            g.drive.place(stop);
            for _ in 0..2 {
                let start = g.drive.position;
                assert!(g.continuous() && g.drive.buzzer == 0.8 && !g.drive.doors);
                g.tick(0.79);
                g.keyboard(key, true, false);
                assert!(g.hold.is_none() && g.drive.ato.is_none());
                g.tick(1.5);
                g.keyboard(key, true, true);
                assert_eq!(
                    (
                        g.drive.buzzer,
                        g.drive.speed,
                        g.drive.position,
                        g.drive.notch
                    ),
                    (0., 0., start, 0)
                );
                g.keyboard(key, false, false);
                tap(&mut g, key);
                assert!(g.drive.notch > 0 || g.drive.ato.is_some());
                tap(&mut g, KeyN);
                tap(&mut g, Space);
                assert!(g.drive.doors);
                tap(&mut g, Space);
            }
        }
    }

    #[test]
    fn stopped_manual_controls_survive_both_door_modes() {
        for reverse in [-1, 0, 1] {
            for notch in [-9, -8, -2, 0] {
                for auto in [false, true] {
                    let mut g = session("K3");
                    let marker = g.drive.position;
                    g.drive.position += 1.23;
                    g.drive.set_direction(reverse);
                    g.drive.power(notch);
                    let expected = (marker + 1.23, notch, reverse);
                    if auto {
                        tap(&mut g, KeyX);
                    } else {
                        tap(&mut g, Space);
                    }
                    assert!(g.drive.doors);
                    if auto {
                        g.tick(8.49);
                        assert!(g.drive.doors && g.continuous());
                        g.tick(0.01);
                    } else {
                        g.tick(30.);
                        assert!(g.drive.doors && !g.continuous());
                        tap(&mut g, Space);
                    }
                    assert!(!g.drive.doors && g.drive.buzzer > 0.79);
                    g.keyboard(KeyW, true, false);
                    g.tick(12.);
                    assert_eq!(
                        (g.drive.position, g.drive.notch, g.drive.reverser),
                        expected
                    );
                    assert!(!g.drive.doors && !g.continuous());
                }
            }
        }
    }

    #[test]
    fn door_tolerance_and_manual_reopening() {
        for delta in [-1.251, -1.25, -1.1, 1.1, 1.25, 1.251] {
            for auto in [true, false] {
                let mut g = session("K7");
                g.drive.position += delta;
                let p = g.drive.position;
                tap(&mut g, if auto { KeyX } else { Space });
                assert_eq!(g.drive.doors, delta.abs() <= 1.25);
                if g.drive.doors {
                    tap(&mut g, Space);
                    assert!(!g.drive.doors && g.drive.buzzer == 0.8 && g.drive.auto_doors == auto);
                    tap(&mut g, Space);
                    assert!(g.drive.doors && !g.drive.auto_doors && g.drive.buzzer == 0.);
                    g.tick(10.);
                    assert!(g.drive.doors && g.drive.dwell == 0.);
                } else {
                    tap(&mut g, KeyF);
                    assert!(g.drive.ato.is_none());
                }
                assert_eq!(g.drive.position, p);
            }
        }
    }

    #[test]
    fn stop_tolerance_selects_the_next_served_station() {
        let mut g = session("K7");
        let marker = g.drive.position;
        let next = g.drive.next(&g.routes[g.key]).d;
        g.drive.position = marker - 1.1;
        assert_eq!(g.drive.next(&g.routes[g.key]).d, next);
        tap(&mut g, KeyF);
        assert!(g.drive.ato.is_some());
        g.tick(400.);
        assert!((g.drive.position - f64::from(next)).abs() < 0.1);
        g.drive.position = marker + 1.1;
        tap(&mut g, BracketRight);
        assert!(f64::from(g.drive.next(&g.routes[g.key]).d) < marker);
    }

    #[test]
    fn natural_stop_does_not_move_to_marker_or_change_brake() {
        for auto in [false, true] {
            for notch in [-9, -5] {
                let mut g = session("K3");
                let marker = g.drive.position;
                g.drive.position = marker - 1.55;
                g.drive.speed = 1.;
                if auto {
                    tap(&mut g, KeyX);
                }
                g.drive.power(notch);
                g.tick(3.);
                assert_eq!(g.drive.speed, 0.);
                assert_eq!(g.drive.notch, notch);
                assert_eq!(g.drive.doors, auto);
                assert!(g.drive.position > marker - 1.25 && g.drive.position < marker - 0.1);
                let actual = g.drive.position;
                g.tick(19.);
                assert_eq!(g.drive.position, actual);
                assert!(!g.drive.doors);
                assert_eq!(g.drive.notch, notch);
            }
        }
    }

    #[test]
    fn direct_reverser_and_end_of_route_keep_manual_controls() {
        let mut g = session("K3");
        for (key, value) in [(BracketRight, -1), (Backslash, 0), (BracketLeft, 1)] {
            tap(&mut g, key);
            assert_eq!(g.drive.reverser, value);
        }
        for reverse in [-1, 1] {
            for brake in [-9, -2] {
                let mut g = session("K3");
                g.drive.set_direction(reverse);
                g.drive.speed = 1.;
                let end = if reverse < 0 {
                    0.
                } else {
                    f64::from(g.routes[g.key].length)
                };
                g.drive.position = end - f64::from(reverse) * 0.02;
                g.drive.power(brake);
                g.tick(1.);
                tap(&mut g, Backslash);
                assert_eq!(
                    (
                        g.drive.position,
                        g.drive.speed,
                        g.drive.notch,
                        g.drive.reverser
                    ),
                    (end, 0., brake, reverse)
                );
            }
        }
    }

    #[test]
    fn one_stop_ato_respects_door_selection() {
        for auto in [false, true] {
            let mut g = session("K9X");
            if auto {
                tap(&mut g, KeyX);
                g.tick(9.31);
            }
            tap(&mut g, KeyF);
            assert!(g.drive.ato.is_some());
            for _ in 0..6000 {
                g.tick(0.1);
                if g.drive.ato.is_none() {
                    break;
                }
            }
            assert_eq!((g.drive.speed, g.drive.notch, g.drive.doors), (0., 0, auto));
            assert_eq!(g.drive.nearby(&g.routes[g.key]).unwrap().name, "마곡나루");
        }
    }

    #[test]
    fn escape_and_flight_freeze_a_half_open_door_until_resume() {
        let mut g = session("K2");
        let mut motion = crate::scenery::DoorMotion::default();
        let update = |motion: &mut crate::scenery::DoorMotion, g: &Game| {
            motion.update(&g.drive, &g.routes[g.key]);
            motion.opening()
        };
        assert_eq!(update(&mut motion, &g), 0.);
        tap(&mut g, Space);
        update(&mut motion, &g);
        g.tick(0.4);
        assert!((update(&mut motion, &g) - 0.5).abs() < 1e-5);
        tap(&mut g, Escape);
        assert_eq!(g.drive.pause_menu, Some(0));
        assert!(!g.wants_flight_pointer());
        g.tick(1.);
        assert!((update(&mut motion, &g) - 0.5).abs() < 1e-5);
        tap(&mut g, ArrowDown);
        tap(&mut g, Enter);
        assert!(g.wants_flight_pointer());
        g.keyboard(KeyW, true, false);
        g.tick(2.);
        assert!(g.drive.paused && !motion.moving(&g.drive));
        assert!((update(&mut motion, &g) - 0.5).abs() < 1e-5);
        tap(&mut g, Escape);
        assert!(!g.wants_flight_pointer() && g.drive.paused);
        tap(&mut g, Digit2);
        assert!(!g.wants_flight_pointer() && g.drive.paused);
        tap(&mut g, KeyP);
        g.tick(0.4);
        assert_eq!(update(&mut motion, &g), 1.);
    }

    #[test]
    fn paused_flight_is_independent_of_driving_and_clock() {
        let mut g = session("K3");
        g.drive.speed = 13.;
        g.keyboard(KeyW, true, false);
        let state = |g: &Game| {
            (
                g.drive.position,
                g.drive.speed,
                g.drive.notch,
                g.drive.clock,
                g.drive.doors,
                g.drive.reverser,
            )
        };
        let before = state(&g);
        tap(&mut g, Escape);
        assert_eq!(g.drive.pause_menu, Some(0));
        assert!(!g.continuous() && g.hold.is_none());
        tap(&mut g, ArrowDown);
        tap(&mut g, Enter);
        assert_eq!(g.drive.camera_title(), "비행");
        assert!(g.drive.paused && g.drive.pause_menu.is_none());
        tap(&mut g, KeyZ);
        tap(&mut g, KeyL);
        let eye = |g: &Game| g.drive.camera(&g.routes[g.key]).0;
        let start = eye(&g);
        for key in [KeyW, KeyD, Space] {
            g.keyboard(key, true, false);
        }
        assert!(g.continuous());
        g.tick(0.5);
        assert!(eye(&g).distance(start) > 1.);
        for key in [KeyW, KeyD, Space] {
            g.keyboard(key, false, false);
        }
        let high = eye(&g);
        g.keyboard(ShiftLeft, true, false);
        g.tick(0.1);
        assert!(eye(&g).y < high.y);
        tap(&mut g, Escape);
        assert!(g.movement.is_empty());
        tap(&mut g, KeyH);
        assert!(!g.drive.hud);
        for key in [Tab, KeyG, F1] {
            tap(&mut g, key);
            tap(&mut g, Escape);
            assert_eq!(g.drive.pause_menu, Some(0));
        }
        g.click(300., 310.);
        assert_eq!(g.drive.camera_title(), "운전실");
        for key in [KeyW, KeyL, KeyD, ArrowDown] {
            tap(&mut g, key);
            g.tick(1.);
        }
        assert_eq!(state(&g), before);
        tap(&mut g, KeyP);
        assert!(!g.drive.paused);
        assert_eq!(state(&g), before);
        g.tick(0.1);
        assert!(g.drive.position > before.0);
    }

    #[test]
    fn detached_camera_streams_along_track_and_keeps_emergency_brake() {
        let mut g = session("K3");
        for index in 1..=8 {
            tap(&mut g, KeyV);
            assert_eq!(g.drive.camera_index(), index % 8);
        }
        tap(&mut g, Digit9);
        let r = &g.routes[g.key];
        let d = &mut g.drive;
        let start = d.camera(r).0;
        let distance = d.capture_distance(r).unwrap();
        let f = r.sample(distance).f;
        d.look(1000., 1000.);
        assert!(d.camera(r).1.is_normalized() && d.pitch < std::f32::consts::FRAC_PI_2);
        d.yaw = f.x.atan2(-f.z);
        d.change_speed(100.);
        for _ in 0..50 {
            d.fly(r, glam::Vec3::Z, 0.1);
        }
        assert_eq!(d.camera(r).0.y, start.y);
        assert!(d.capture_distance(r).unwrap() > distance + 650.);
        let moved = d.camera(r);
        tap(&mut g, Digit0);
        assert_eq!(g.drive.camera(&g.routes[g.key]), moved);
        tap(&mut g, Digit1);
        assert_eq!(g.drive.notch, -9);
        tap(&mut g, Escape);
        g.click(330., 510.);
        tap(&mut g, Enter);
        assert!(g.drive.flight_speed().is_none() && !g.drive.paused);
        assert_eq!(g.drive.notch, 0);
    }

    #[test]
    fn emergency_and_camera_digits_cancel_held_traction() {
        let mut g = session("K3");
        for k in [Digit1, Numpad1] {
            tap(&mut g, Numpad5);
            g.keyboard(KeyW, true, false);
            tap(&mut g, k);
            g.tick(2.);
            assert_eq!(g.drive.notch, -9);
            assert_eq!(g.drive.view, View::Drone);
            assert!(g.hold.is_none());
            tap(&mut g, KeyN);
        }
        for (key, v) in [
            (Numpad2, View::Cab),
            (Numpad3, View::Front),
            (Numpad4, View::Chase),
            (Numpad5, View::Drone),
            (Numpad6, View::Platform),
            (Numpad7, View::Saloon),
        ] {
            tap(&mut g, key);
            assert_eq!(g.drive.view, v);
        }
    }

    #[test]
    fn smooth_cursor_follow_is_optional_and_cancellable() {
        let mut g = session("K3");
        g.drive.aim(1., 1.);
        g.tick(0.1);
        assert_eq!(g.drive.yaw, 0.);
        tap(&mut g, KeyY);
        g.drive.aim(0.7, -0.5);
        assert!(g.continuous());
        g.tick(0.05);
        assert!(g.drive.yaw > 0. && g.drive.yaw < 0.805 && g.drive.pitch < 0.);
        g.tick(1.);
        assert!(!g.continuous());
        tap(&mut g, KeyR);
        assert_eq!(g.drive.yaw, 0.);
        tap(&mut g, KeyY);
        g.drive.aim(0.3, 1.);
        assert!(!g.drive.follow && g.drive.cursor_target.is_none());
    }

    #[test]
    fn menu_preserves_choices_and_clock_runs_across_midnight() {
        assert_eq!(crate::parse_time("23:59"), Some(1439));
        for invalid in ["24:00", "12:60", "5:00", "--:--"] {
            assert_eq!(crate::parse_time(invalid), None);
        }
        let mut g = session("K3");
        g.drive.start_time(0);
        tap(&mut g, Tab);
        tap(&mut g, KeyK);
        tap(&mut g, KeyY);
        assert_eq!(g.drive.menu_minutes, 1439);
        tap(&mut g, Escape);
        assert_eq!(g.drive.clock, 0.);
        assert!(!g.drive.follow);
        tap(&mut g, Tab);
        g.click(575., 365.);
        g.click(330., 415.);
        tap(&mut g, ArrowRight);
        tap(&mut g, KeyV);
        tap(&mut g, Enter);
        assert_eq!(g.drive.clock, 86340.);
        assert!(g.drive.follow);
        g.tick(65.);
        assert_eq!(g.drive.clock, 5.);
        tap(&mut g, KeyP);
        g.tick(4.);
        tap(&mut g, KeyP);
        assert_eq!(g.drive.clock, 5.);
        tap(&mut g, Tab);
        g.tick(30.);
        assert_eq!(g.drive.clock, 5.);
        assert_eq!(g.drive.menu_minutes, 1439);
        tap(&mut g, KeyL);
        tap(&mut g, KeyJ);
        tap(&mut g, KeyH);
        assert_eq!(g.drive.menu_minutes, 0);
        tap(&mut g, Escape);
        assert_eq!(g.drive.departure, 1439);
        for (hh, shade) in [(0, 1.), (6, 0.5), (12, 0.), (18, 0.5), (22, 1.)] {
            g.drive.start_time(hh * 60);
            assert_eq!(g.drive.darkness(), shade);
        }
    }

    #[test]
    fn menu_accepts_hhmm_digits_without_activating_driving_keys() {
        let mut g = session("K3");
        tap(&mut g, Tab);
        for key in [Digit2, Digit4, Backspace, Numpad1, Numpad8, Numpad3] {
            tap(&mut g, key);
        }
        tap(&mut g, Enter);
        assert!(g.drive.menu);
        tap(&mut g, Digit5);
        tap(&mut g, Enter);
        assert!(!g.drive.menu);
        assert_eq!(g.drive.departure, 18 * 60 + 35);
        assert_eq!(g.drive.view, View::Cab);
        assert_eq!(g.drive.notch, 0);
    }

    #[test]
    fn camera_keys_and_lights() {
        let mut g = session("K3");
        for (key, view) in [
            (Digit6, View::Platform),
            (Digit7, View::Saloon),
            (Digit5, View::Drone),
            (Digit4, View::Chase),
            (Digit3, View::Front),
            (Digit2, View::Cab),
        ] {
            tap(&mut g, key);
            assert_eq!(g.drive.view, view);
            let (p, v, up) = g.drive.camera(&g.routes[g.key]);
            assert!(p.is_finite() && v.is_normalized() && up.is_normalized());
        }
        g.shift = true;
        g.keyboard(ArrowDown, true, false);
        g.keyboard(ArrowLeft, true, false);
        g.tick(0.25);
        assert!(g.drive.pitch < 0. && g.drive.yaw < 0. && g.drive.reverser == 1);
        tap(&mut g, PageUp);
        assert!(g.drive.height > 0.);
        g.shift = false;
        let (eye, _, _) = g.drive.camera(&g.routes[g.key]);
        tap(&mut g, PageUp);
        assert!(g.drive.seat > 0.);
        let (moved, _, _) = g.drive.camera(&g.routes[g.key]);
        assert!((eye.distance(moved) - 0.025).abs() < 0.01);
        tap(&mut g, KeyM);
        assert!(g.drive.muted);
        tap(&mut g, KeyR);
        assert_eq!((g.drive.yaw, g.drive.pitch, g.drive.height), (0., 0., 0.));
        tap(&mut g, F3);
        tap(&mut g, KeyU);
        tap(&mut g, KeyO);
        tap(&mut g, KeyL);
        assert!(
            g.drive.fps.is_some()
                && !g.drive.lights
                && g.drive.fog_lights
                && g.drive.darkness() == 1.
        );
    }
}
