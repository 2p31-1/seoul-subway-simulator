use crate::{Drive, Route, View, render::Renderer};
use std::{sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition},
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

include!(concat!(env!("OUT_DIR"), "/controller.rs"));

struct Game {
    routes: Arc<Vec<Route>>,
    key: usize,
    selection: (usize, usize),
    drive: Drive,
    left: bool,
    right: bool,
    up: bool,
    down: bool,
    shift: bool,
    hold: Option<(KeyCode, f64)>,
}

impl Game {
    fn nearest(&self, key: usize, d: f64) -> usize {
        let stops = &self.routes[key].stops;
        stops
            .iter()
            .enumerate()
            .filter(|(i, s)| s.serve && i + 1 < stops.len())
            .min_by(|(_, a), (_, b)| (a.d as f64 - d).abs().total_cmp(&(b.d as f64 - d).abs()))
            .map_or(0, |(i, _)| i)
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
        match k {
            Tab | Escape => self.drive.menu = false,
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
            Enter | NumpadEnter => {
                self.key = key;
                self.drive.place(&stops[i]);
            }
            _ => (),
        }
    }
    fn reset_keys(&mut self) {
        self.left = false;
        self.right = false;
        self.up = false;
        self.down = false;
        self.hold = None;
    }
    fn keyboard(&mut self, k: KeyCode, pressed: bool, repeat: bool) {
        use KeyCode::*;
        if !pressed {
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
        if self.drive.menu {
            if !repeat || matches!(k, ArrowLeft | ArrowRight | ArrowUp | ArrowDown) {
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
        if k == Tab {
            self.selection = (self.key, self.nearest(self.key, self.drive.position));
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
            KeyB | Slash => d.power(-9),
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
            KeyL => d.night = !d.night,
            KeyM => d.muted = !d.muted,
            KeyU => d.lights = !d.lights,
            KeyO => d.fog_lights = !d.fog_lights,
            KeyX => d.toggle_door_mode(&self.routes[self.key]),
            KeyD | Space => d.toggle_doors(&self.routes[self.key]),
            PageUp => d.move_eye(0.025, self.shift),
            PageDown => d.move_eye(-0.025, self.shift),
            Digit1 => d.view(View::Cab),
            Digit2 => d.view(View::Front),
            Digit3 => d.view(View::Chase),
            Digit4 => d.view(View::Drone),
            _ => (),
        }
    }
    fn continuous(&self) -> bool {
        let d = &self.drive;
        if d.menu || d.help {
            return false;
        }
        self.left
            || self.right
            || self.up
            || self.down
            || self.hold.is_some()
            || d.fps.is_some()
            || (!d.paused
                && (d.buzzer > 0.
                    || d.dwell > 0.
                    || (!d.doors && (d.speed > 0. || d.notch > 0 || d.ato.is_some()))))
    }
    fn tick(&mut self, dt: f64) {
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
            d.advance(&self.routes[self.key], dt);
        }
    }
    fn click(&mut self, x: f64, y: f64) {
        if !self.drive.menu {
            return;
        }
        if (244.0..675.).contains(&x) && (529.0..595.).contains(&y) {
            self.selector(KeyCode::Enter);
        } else if (698.0..1033.).contains(&x) && (190.0..600.).contains(&y) {
            let index = self.selection.1 as i32 + ((y - 380.) / 43.).round() as i32;
            if index >= 0 {
                self.station(index as usize)
            }
        } else if (240.0..650.).contains(&x) && (385.0..437.).contains(&y) {
            self.selector(if x < 296. {
                KeyCode::ArrowLeft
            } else if x < 394. {
                KeyCode::ArrowRight
            } else {
                KeyCode::KeyV
            });
        }
    }
}

struct App {
    game: Game,
    audio: Option<crate::audio::Audio>,
    pa: Option<crate::announcement::Announcement>,
    renderer: Option<Renderer>,
    window: Option<Arc<Window>>,
    previous: Instant,
    count: u64,
    frames: Option<u64>,
    fps_start: Instant,
    fps_count: u32,
    mouse: PhysicalPosition<f64>,
    drag: bool,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("서울 지하철 시뮬레이터  ·  Metal")
            .with_inner_size(LogicalSize::new(1280., 720.))
            .with_min_inner_size(LogicalSize::new(800., 450.));
        let window = Arc::new(el.create_window(attrs).expect("macOS window"));
        let size = window.inner_size();
        let renderer = Renderer::new(Some(window.clone()), size.width, size.height);
        self.renderer = Some(renderer);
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
                | WindowEvent::Resized(_)
                | WindowEvent::Occluded(false)
                | WindowEvent::Focused(_)
        ) || (self.drag && matches!(&event, WindowEvent::CursorMoved { .. }))
        {
            if !g.continuous() {
                self.previous = Instant::now();
            }
            renderer.invalidate_ui();
            window.request_redraw();
        }
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(size) => renderer.resize(size.width, size.height),
            WindowEvent::Focused(false) => {
                g.reset_keys();
                g.shift = false;
                self.drag = false;
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                g.shift = modifiers.state().shift_key();
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = now.duration_since(self.previous).as_secs_f64().min(0.1);
                self.previous = now;
                g.tick(dt);
                if self.frames.is_none() {
                    if g.drive.muted {
                        self.audio = None;
                        self.pa = None;
                    } else {
                        self.pa
                            .get_or_insert_with(crate::announcement::Announcement::new)
                            .update(&g.drive, &g.routes[g.key]);
                        self.audio
                            .get_or_insert_with(crate::audio::Audio::new)
                            .update(&g.drive, &g.routes[g.key]);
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
                let again = g.continuous() || self.frames.is_some();
                if !again {
                    renderer.invalidate_ui();
                }
                renderer.draw(&g.routes, g.key, &g.drive, g.selection, None, Some(window));
                self.count += 1;
                if self.frames.is_some_and(|n| self.count >= n) {
                    println!(
                        "Metal {} frames  {:.2}m  {:.1} km/h",
                        self.count,
                        g.drive.position,
                        g.drive.speed * 3.6
                    );
                    el.exit()
                } else if again {
                    window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    g.keyboard(code, event.state == ElementState::Pressed, event.repeat);
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                self.drag = state == ElementState::Pressed && !g.drive.menu && !g.drive.help;
                if state == ElementState::Pressed && g.drive.menu {
                    let size = window.inner_size();
                    let scale = (size.width as f64 / 1280.).min(size.height as f64 / 720.);
                    g.click(
                        (self.mouse.x - size.width as f64 * 0.5) / scale + 640.,
                        (self.mouse.y - size.height as f64 * 0.5) / scale + 360.,
                    );
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if self.drag && !g.drive.menu && !g.drive.help {
                    let scale = g.drive.fov.min(65.).to_radians()
                        / window.inner_size().height.max(1) as f32;
                    g.drive.look(
                        (position.x - self.mouse.x) as f32 * scale,
                        (self.mouse.y - position.y) as f32 * scale,
                    );
                }
                self.mouse = position;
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
                } else if !g.drive.help {
                    if g.shift && g.drive.view == View::Cab {
                        g.drive.move_eye(step * 0.025, false);
                    } else {
                        g.drive.fov = (g.drive.fov - step * 2.5).clamp(24., 112.);
                    }
                }
            }
            _ => (),
        }
    }
}

pub fn launch(
    routes: Arc<Vec<Route>>,
    key: usize,
    index: usize,
    drive: Drive,
    frames: Option<u64>,
) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    let game = Game {
        routes,
        key,
        selection: (key, index),
        drive,
        left: false,
        right: false,
        up: false,
        down: false,
        shift: false,
        hold: None,
    };
    let now = Instant::now();
    let mut app = App {
        audio: None,
        pa: None,
        game,
        renderer: None,
        window: None,
        previous: now,
        count: 0,
        frames,
        fps_start: now,
        fps_count: 0,
        mouse: PhysicalPosition::default(),
        drag: false,
    };
    event_loop.run_app(&mut app).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    use std::sync::OnceLock;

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
            drive,
            left: false,
            right: false,
            up: false,
            down: false,
            shift: false,
            hold: None,
        }
    }

    fn tap(game: &mut Game, k: KeyCode) {
        game.keyboard(k, true, false);
        game.keyboard(k, false, false);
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
    fn camera_keys_and_lights() {
        let mut g = session("K3");
        for (key, view) in [
            (Digit4, View::Drone),
            (Digit3, View::Chase),
            (Digit2, View::Front),
            (Digit1, View::Cab),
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
        assert!(g.drive.fps.is_some() && !g.drive.lights && g.drive.fog_lights && g.drive.night);
    }
}
