//! An embedded session for hosts that own their own view and run loop
//! (the iOS UIKit shell through `crate::ios`). It drives the same `Game`
//! as the macOS winit `App`: keyboard map, selector, map, pause menu and
//! simulation, so every mode of the desktop build stays reachable.
use super::{Game, KeyCode, hud};
use crate::{
    Drive, Route, View,
    map_data::{MapCourse, MapData},
    render::{FrameOutcome, MemoryPressure, OptionKind, Renderer, SkipReason, SurfaceSource},
};
use glam::Vec2;
use serde_json::{Value, json};
use std::collections::HashSet;
use winit::{
    dpi::{PhysicalPosition, PhysicalSize},
    event::{DeviceId, ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent},
};

/// Camera names in `Drive::camera_index` order, as the native UI spells them.
pub(crate) const VIEWS: [&str; 8] = [
    "cab", "front", "chase", "drone", "platform", "cabin", "free", "fly",
];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Frame {
    Presented,
    Skipped,
    Error,
}

pub(crate) struct Host {
    game: Game,
    renderer: Renderer,
    audio: Option<crate::audio::Audio>,
    pa: Option<crate::announcement::Announcement>,
    last_traction: Option<(usize, bool, bool)>,
    volume: f32,
    width: u32,
    height: u32,
    scale: f64,
    insets: [f32; 4],
    active: bool,
    /// Host timestamp of the last simulated frame.
    previous: Option<f64>,
    /// Idle redraw deadline (clock second or waiting passengers).
    due: f64,
    dirty: bool,
    mouse: PhysicalPosition<f64>,
    drag: bool,
    /// Follow mode (Y): a touch held on the view aims the eye at it.
    aiming: bool,
    held: HashSet<KeyCode>,
    touch: bool,
    /// Bands covered by the host's own controls, in points.
    overlay: [f32; 4],
    /// Drawable pixels at creation, before the host applies render scale.
    native_pixels: u64,
    fps_start: f64,
    fps_count: u32,
}

fn device() -> DeviceId {
    DeviceId::dummy()
}

/// Physical pixels to the desktop's normalized aim point: x −1 (left) to 1
/// (right), y 1 (top) to −1 (bottom), as `Game` does for the mouse.
fn aim_point(p: PhysicalPosition<f64>, width: u32, height: u32) -> (f32, f32) {
    let (w, h) = (width.max(1) as f32, height.max(1) as f32);
    (2. * p.x as f32 / w - 1., 1. - 2. * p.y as f32 / h)
}

fn notch_label(notch: i32) -> String {
    match notch {
        -9 => "EB".into(),
        n if n < 0 => format!("B{}", -n),
        0 => "N".into(),
        n => format!("P{n}"),
    }
}

fn clock_text(minutes_of_day: f64) -> String {
    let m = minutes_of_day.rem_euclid(1440.) as u32;
    format!("{:02}:{:02}", m / 60, m % 60)
}

impl Host {
    pub(crate) fn new(
        launch: crate::cli::Launch,
        source: SurfaceSource,
        width: u32,
        height: u32,
        scale: f64,
    ) -> Result<Self, String> {
        let renderer =
            Renderer::with_source(source, width, height, scale, None).map_err(|e| e.to_string())?;
        let crate::cli::Launch {
            routes,
            key,
            index,
            drive,
            startup,
            sampled_traction,
            touch,
            ..
        } = launch;
        let mut host = Self {
            game: Game::new(routes, key, index, drive, sampled_traction, startup),
            renderer,
            audio: None,
            pa: None,
            last_traction: None,
            volume: 1.,
            width: width.max(1),
            height: height.max(1),
            scale,
            insets: [0.; 4],
            active: true,
            previous: None,
            due: 0.,
            dirty: true,
            mouse: PhysicalPosition::default(),
            drag: false,
            aiming: false,
            held: HashSet::new(),
            touch,
            overlay: [0.; 4],
            native_pixels: width.max(1) as u64 * height.max(1) as u64,
            fps_start: 0.,
            fps_count: 0,
        };
        host.sync_touch();
        Ok(host)
    }

    fn size(&self) -> PhysicalSize<u32> {
        PhysicalSize::new(self.width, self.height)
    }

    fn px(&self, x_pt: f32, y_pt: f32) -> PhysicalPosition<f64> {
        PhysicalPosition::new(x_pt as f64 * self.scale, y_pt as f64 * self.scale)
    }

    /// Hand the touch layout to the HUD: the larger of the safe area and
    /// the host's control bands, in pixels.
    fn sync_touch(&mut self) {
        let scale = self.scale as f32;
        let insets: [f32; 4] = std::array::from_fn(|i| self.insets[i].max(self.overlay[i]) * scale);
        self.game.drive.touch = self.touch.then_some(crate::hud::TouchHud { insets });
        self.wake();
    }

    pub(crate) fn set_touch(&mut self, on: bool) {
        self.touch = on;
        self.sync_touch();
    }

    pub(crate) fn set_overlay(&mut self, overlay: [f32; 4]) {
        self.overlay = overlay.map(|v| if v.is_finite() { v.max(0.) } else { 0. });
        self.sync_touch();
    }

    fn wake(&mut self) {
        self.dirty = true;
        self.renderer.invalidate_ui();
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32, scale: f64, insets: [f32; 4]) {
        let (width, height) = (width.max(1), height.max(1));
        let scale = if scale.is_finite() && scale > 0. {
            scale
        } else {
            1.
        };
        self.width = width;
        self.height = height;
        self.scale = scale;
        self.insets = insets.map(|v| if v.is_finite() { v.max(0.) } else { 0. });
        self.renderer.resize(width, height, scale);
        self.sync_touch();
    }

    pub(crate) fn set_active(&mut self, active: bool) {
        if active == self.active {
            return;
        }
        self.active = active;
        let g = &mut self.game;
        if !active {
            // Same as losing window focus on macOS, plus no sound or GPU
            // work in the background.
            g.reset_keys();
            // Leaving the app pauses any trip; coming back never resumes it
            // by itself (the driver chooses 계속 운전).
            if !g.drive.menu && !g.drive.help && g.drive.map.is_none() && !g.startup {
                g.open_pause();
            }
            g.shift = false;
            self.drag = false;
            self.stop_aim();
            self.held.clear();
            self.audio = None;
            self.pa = None;
            self.last_traction = None;
            self.renderer.suspend();
        } else {
            // A failed resume stays suspended and is retried next time.
            if let Err(e) = self.renderer.resume(None) {
                eprintln!("{e}");
                self.active = false;
                return;
            }
            self.previous = None;
            self.wake();
        }
    }

    pub(crate) fn memory_warning(&mut self, level: u32) {
        self.renderer.trim_memory(if level >= 2 {
            MemoryPressure::Critical
        } else {
            MemoryPressure::Warning
        });
        self.wake();
    }

    fn sound(&mut self) {
        let g = &self.game;
        if g.startup {
            return;
        }
        let muted = g.drive.muted || self.volume <= 0.;
        let traction = (g.key, g.sampled_traction, muted);
        if self.last_traction != Some(traction) {
            self.last_traction = Some(traction);
            if !muted {
                let audio = self.audio.get_or_insert_with(crate::audio::Audio::new);
                audio.set_sampled(g.sampled_traction);
                audio.set_volume(self.volume);
            }
        }
        if muted {
            self.audio = None;
            self.pa = None;
        } else {
            let volume = self.volume;
            let pa = self.pa.get_or_insert_with(|| {
                let mut pa = crate::announcement::Announcement::new();
                pa.set_volume(volume);
                pa
            });
            pa.update(&g.drive, &g.routes[g.key]);
            if let Some(audio) = &mut self.audio {
                audio.update(&g.drive, &g.routes[g.key]);
            }
        }
    }

    /// One display tick. Simulates and draws only when something moves,
    /// mirroring the macOS app's redraw policy.
    pub(crate) fn frame(&mut self, now: f64) -> Frame {
        if !self.active || !now.is_finite() {
            return Frame::Skipped;
        }
        let continuous = self.game.continuous();
        let due = self.previous.is_none() || now >= self.due;
        if !(continuous || self.dirty || due || self.renderer.needs_redraw()) {
            return Frame::Skipped;
        }
        let elapsed = self.previous.map_or(0., |p| (now - p).max(0.));
        self.previous = Some(now);
        self.dirty = false;
        let dt = elapsed.min(0.1);
        let g = &mut self.game;
        if !continuous {
            g.drive.clock_step(elapsed - dt);
        }
        g.tick(dt);
        self.sound();
        let g = &mut self.game;
        self.fps_count += 1;
        let span = now - self.fps_start;
        if span >= 0.5 {
            if let Some(fps) = &mut g.drive.fps {
                *fps = (self.fps_count as f64 / span) as f32;
            }
            self.fps_count = 0;
            self.fps_start = now;
        }
        let again = g.continuous();
        if !again {
            self.renderer.invalidate_ui();
        }
        let outcome = self
            .renderer
            .draw(&g.routes, g.key, &g.drive, g.selection, None, None);
        let g = &self.game;
        self.due = if again || g.drive.menu || g.drive.help || g.drive.paused {
            f64::INFINITY
        } else {
            // Keep subtle head motion visible at a standstill.
            let mut until = 1. - g.drive.clock.fract();
            if self.renderer.has_waiting_passengers() {
                until = until.min(1. / 15.);
            }
            now + until
        };
        if again {
            self.due = now;
        }
        match outcome {
            FrameOutcome::Presented | FrameOutcome::Rendered | FrameOutcome::Saved => {
                Frame::Presented
            }
            FrameOutcome::Skipped(SkipReason::NoSurface) => Frame::Error,
            FrameOutcome::Skipped(_) => {
                self.dirty = true;
                Frame::Skipped
            }
        }
    }

    // ---- Input ----------------------------------------------------------

    pub(crate) fn key(&mut self, code: KeyCode, pressed: bool, modifiers: u32) {
        self.game.shift = modifiers & 1 != 0;
        let repeat = if pressed {
            !self.held.insert(code)
        } else {
            self.held.remove(&code);
            false
        };
        self.game.keyboard(code, pressed, repeat);
        self.wake();
    }

    fn map_event(&mut self, event: WindowEvent) -> bool {
        self.game.drive.map.is_some() && self.game.map_pointer(&event, self.size(), self.mouse)
    }

    pub(crate) fn pointer(&mut self, phase: u32, x_pt: f32, y_pt: f32) {
        if !(x_pt.is_finite() && y_pt.is_finite()) {
            return;
        }
        self.wake();
        let position = self.px(x_pt, y_pt);
        let button = |state| WindowEvent::MouseInput {
            device_id: device(),
            state,
            button: MouseButton::Left,
        };
        // A touch has no hover: move there first, as a mouse would have.
        let moved = WindowEvent::CursorMoved {
            device_id: device(),
            position,
        };
        match phase {
            0 => {
                self.map_event(moved);
                self.mouse = position;
                if self.map_event(button(ElementState::Pressed)) {
                    self.drag = false;
                    return;
                }
                let g = &self.game;
                let menu = g.drive.menu || g.drive.pause_menu.is_some();
                self.drag = !menu && !g.drive.help;
                // Touch has no hover: in follow mode the finger itself is
                // the aim point while it is down, instead of a look drag.
                self.aiming = self.drag && self.can_aim();
                if self.aiming {
                    self.drag = false;
                    self.aim(position);
                    return;
                }
                // Touch HUDs draw no buttons, so nothing invisible is hit.
                if menu && !self.touch {
                    let g = &mut self.game;
                    let (x, y) = hud::menu_point(
                        self.width,
                        self.height,
                        self.scale,
                        position.x,
                        position.y,
                    );
                    g.click(x, y);
                }
            }
            1 => {
                if self.map_event(moved) {
                    self.mouse = position;
                    return;
                }
                if self.aiming && !self.can_aim() {
                    // A menu, map or flight took over mid-gesture.
                    self.stop_aim();
                } else if self.aiming {
                    self.aim(position);
                } else if self.drag {
                    let dx = position.x - self.mouse.x;
                    let dy = position.y - self.mouse.y;
                    self.look_px(dx, dy);
                }
                self.mouse = position;
            }
            2 => {
                self.map_event(moved);
                self.mouse = position;
                self.map_event(button(ElementState::Released));
                self.drag = false;
                // Lifting the finger stops easing; the view stays put.
                self.stop_aim();
            }
            _ => self.cancel_pointer(),
        }
    }

    /// A cancelled touch (a pinch taking over, a system gesture) ends the
    /// gesture without its release: no map pan, no station pick, no click.
    fn cancel_pointer(&mut self) {
        if let Some(map) = &mut self.game.drive.map {
            map.drag_distance = None;
        }
        self.drag = false;
        self.stop_aim();
    }

    /// Follow-mode touch aiming applies only while driving freely: never
    /// over the selector, menus, help, the map or in flight.
    fn can_aim(&self) -> bool {
        let g = &self.game;
        let d = &g.drive;
        d.follow
            && d.flight_speed().is_none()
            && !g.startup
            && !d.menu
            && !d.help
            && d.pause_menu.is_none()
            && d.map.is_none()
    }

    fn aim(&mut self, p: PhysicalPosition<f64>) {
        let (x, y) = aim_point(p, self.width, self.height);
        self.game.drive.aim(x, y);
    }

    /// Ends a touch aim: the eye keeps its direction, the target is dropped.
    fn stop_aim(&mut self) {
        if std::mem::take(&mut self.aiming) {
            self.game.drive.cursor_target = None;
        }
    }

    fn look_px(&mut self, dx: f64, dy: f64) {
        let d = &mut self.game.drive;
        if d.menu || d.help || d.pause_menu.is_some() || d.map.is_some() {
            return;
        }
        let scale = d.fov.min(65.).to_radians() / self.height.max(1) as f32;
        d.look(dx as f32 * scale, -dy as f32 * scale);
    }

    pub(crate) fn look(&mut self, dx_pt: f32, dy_pt: f32) {
        if dx_pt.is_finite() && dy_pt.is_finite() {
            self.look_px(dx_pt as f64 * self.scale, dy_pt as f64 * self.scale);
            self.wake();
        }
    }

    pub(crate) fn zoom(&mut self, step: f32) {
        if !step.is_finite() {
            return;
        }
        self.wake();
        if self.map_event(WindowEvent::MouseWheel {
            device_id: device(),
            delta: MouseScrollDelta::LineDelta(0., step),
            phase: TouchPhase::Moved,
        }) {
            return;
        }
        let g = &mut self.game;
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

    // ---- State and commands --------------------------------------------

    fn route(&self) -> &Route {
        &self.game.routes[self.game.key]
    }

    pub(crate) fn state(&self) -> Value {
        let g = &self.game;
        let d = &g.drive;
        let route = self.route();
        let screen = if d.map.is_some() {
            "map"
        } else if d.menu {
            "selector"
        } else if d.help {
            "help"
        } else if d.pause_menu.is_some() {
            "paused"
        } else {
            "driving"
        };
        let (skey, sstop) = g.selection;
        let sroute = &g.routes[skey];
        let terminal = |r: &Route| r.stops.last().map_or(String::new(), |s| s.name.clone());
        let eye = d.camera(route).0;
        let doors = self.renderer.door_motion(d);
        let sel = &g.routes[g.selection.0];
        let sel_stop = sel.stops.get(g.selection.1);
        let sel_departure = sel_stop.map(|s| s.serve && g.selection.1 + 1 < sel.stops.len());
        let mut state = json!({
            "screen": screen,
            "startup": g.startup,
            "view": VIEWS[d.camera_index().min(7)],
            "view_title": d.camera_title(),
            "speed_kmh": d.speed * 3.6,
            "notch": notch_label(d.notch),
            "notch_index": d.notch,
            "split_handle": route.twin,
            "reverser": match d.reverser { 1 => "F", -1 => "R", _ => "N" },
            "doors_open": d.doors,
            "door_mode": if d.auto_doors { "auto" } else { "manual" },
            "traction_ready": d.traction_ready(),
            "ato": d.ato.is_some(),
            "route": g.key,
            "line": route.name,
            "code": route.code,
            "direction": format!("{} 방면", terminal(route)),
            "position_m": d.position,
            "time": clock_text(d.clock / 60.),
            "paused": d.paused,
            "muted": d.muted,
            "hud": d.hud,
            "help": d.help,
            "follow_mouse": d.follow,
            "headlight": d.lights,
            "fog_lights": d.fog_lights,
            "fov": d.fov,
            "fps": d.fps,
            "sampled_traction": g.sampled_traction,
            "touch": self.touch,
            "selector": {
                "route": skey,
                "stop": sstop,
                "line": sroute.name,
                "code": sroute.code,
                "direction": format!("{} 방면", terminal(sroute)),
                "station": sroute.stops.get(sstop).map(|s| s.name.as_str()),
                "time": clock_text(d.menu_minutes as f64),
                "digits": d.menu_digits,
                "follow": d.menu_follow,
            },
            "pause_menu": d.pause_menu.map(|index| json!({
                "index": index,
                "count": hud::PAUSE_COUNT,
                "items": hud::pause_labels(),
            })),
            "insets": self.insets,
        });
        let extra = json!({
            "route_key": g.key,
            "stop_index": route.nearest_departure(d.position),
            "notch_min": -9,
            "notch_max": 5,
            "fog_light": d.fog_lights,
            "pause_menu_open": d.pause_menu.is_some(),
            "at_station": d.nearby(route).map(|s| s.name.as_str()),
            "ato_available": Drive::supports_ato(route),
            "ato_ready": self.ato_ready(),
            "selector_stop_serve": sel_stop.map(|s| s.serve),
            "selector_stop_departure": sel_departure,
            "selector_dir": sel.dir,
            // Door leaves as last drawn (null before the first frame).
            "door_phase": doors.map(|(opening, _)| opening),
            "doors_moving": doors.map(|(_, moving)| moving),
            "map_zoom": d.map.as_ref().map(|m| m.view.zoom(m.data)),
            // Departure buzzer still sounding: traction is refused until 0.
            "buzzer_s": d.buzzer,
            "buzzer_active": d.buzzer > 0.,
            // set_direction only acts at a standstill in neutral without ATO.
            "reverser_ready": d.ato.is_none() && d.speed == 0. && d.notch == 0,
            "flight_speed": d.flight_speed(),
            "fps_visible": d.fps.is_some(),
            "night": d.darkness() > 0.5,
            "darkness": d.darkness(),
            "yaw": d.yaw.to_degrees(),
            "pitch": d.pitch.to_degrees(),
            "eye": [eye.x, eye.y, eye.z],
        });
        if let (Some(state), Value::Object(extra)) = (state.as_object_mut(), extra) {
            state.extend(extra);
        }
        state
    }

    pub(crate) fn catalog(&self) -> Value {
        let routes = &self.game.routes;
        json!({ "routes": catalog_routes(routes, &MapData::shared(routes).courses), "views": VIEWS })
    }

    fn select(&mut self, cmd: &Value) -> bool {
        let routes = &self.game.routes;
        let key = cmd["route"]
            .as_u64()
            .map_or(self.game.selection.0, |k| k as usize);
        let Some(route) = routes.get(key) else {
            return false;
        };
        let stop = cmd["stop"]
            .as_u64()
            .map_or(route.default_stop, |s| s as usize);
        if !route.stops.get(stop).is_some_and(|s| s.serve) || stop + 1 >= route.stops.len() {
            return false;
        }
        let minutes = match cmd["time"].as_str() {
            Some(t) => match crate::parse_time(t) {
                Some(m) => Some(m),
                None => return false,
            },
            None => None,
        };
        let d = &mut self.game.drive;
        if !d.menu {
            if d.map.is_some() {
                return false;
            }
            self.game.keyboard(KeyCode::Tab, true, false);
            self.game.keyboard(KeyCode::Tab, false, false);
        }
        let d = &mut self.game.drive;
        d.menu_digits.clear();
        if let Some(m) = minutes {
            d.menu_minutes = m;
        }
        if let Some(follow) = cmd["follow"].as_bool() {
            d.menu_follow = follow;
        }
        self.game.selection = (key, stop);
        true
    }

    fn tap(&mut self, k: KeyCode) {
        self.game.keyboard(k, true, false);
        self.game.keyboard(k, false, false);
    }

    pub(crate) fn command(&mut self, cmd: &Value) -> bool {
        self.wake();
        let on = |name: &str| cmd[name].as_bool();
        let applied = match cmd["cmd"].as_str().unwrap_or("") {
            "selector" => self.select(cmd),
            "start" => {
                if !self.select(cmd) {
                    return false;
                }
                let g = &mut self.game;
                let (key, stop) = g.selection;
                g.startup = false;
                g.key = key;
                g.drive.place(&g.routes[key].stops[stop]);
                true
            }
            "menu" => match on("open") {
                Some(true) if !self.game.drive.menu => self.select(&json!({})),
                Some(false) if self.game.drive.menu && !self.game.startup => {
                    self.game.drive.menu = false;
                    true
                }
                Some(_) => true,
                None => false,
            },
            "map" => match (on("open"), self.game.drive.map.is_some()) {
                (Some(true), false) | (Some(false), true) if !self.game.drive.help => {
                    // G opens the map from driving or the selector; Escape
                    // closes it back to where it was opened.
                    let k = if self.game.drive.map.is_some() {
                        KeyCode::Escape
                    } else {
                        KeyCode::KeyG
                    };
                    self.tap(k);
                    true
                }
                (Some(open), is_open) => open == is_open,
                _ => false,
            },
            "view" => match cmd["view"]
                .as_str()
                .and_then(|v| VIEWS.iter().position(|n| *n == v))
            {
                Some(index) if !self.game.drive.menu && self.game.drive.map.is_none() => {
                    self.release_inputs();
                    self.game.drive.pause_menu = None;
                    let route = &self.game.routes[self.game.key];
                    self.game.drive.select_camera(route, index);
                    true
                }
                _ => false,
            },
            "notch" => match cmd["value"].as_i64() {
                Some(n) if self.driving() => {
                    let n = n.clamp(-9, 5) as i32;
                    let twin = self.route().twin;
                    let d = &mut self.game.drive;
                    let current = if d.ato.is_some() { 0 } else { d.notch };
                    // A lever gesture names the notch it started from; a
                    // stale gesture (EB applied meanwhile) is refused.
                    if cmd["from"]
                        .as_i64()
                        .is_some_and(|from| from != current as i64)
                    {
                        self.game.hold = None;
                        return false;
                    }
                    // Never straight from EB, or (split handles) from any
                    // brake, into power: pass through N first.
                    if n > 0 && (current == -9 || twin && current < 0) {
                        self.game.hold = None;
                        return false;
                    }
                    // Same rule as a refused W/Z: no traction before
                    // clearance, and nothing is queued for later.
                    if n > 0 && !d.traction_ready() {
                        self.game.hold = None;
                        return false;
                    }
                    d.power(n);
                    self.game.hold = None;
                    self.game.drive.notch == n
                }
                _ => false,
            },
            "doors" if self.driving() => {
                let route = &self.game.routes[self.game.key];
                self.game.drive.toggle_doors(route);
                true
            }
            "door_mode" if self.driving() => {
                let route = &self.game.routes[self.game.key];
                self.game.drive.toggle_door_mode(route);
                true
            }
            // Engage only; never toggles ATO off (F does that).
            "dispatch" if self.driving() => {
                if self.game.drive.ato.is_some() {
                    return true;
                }
                if !self.ato_ready() {
                    return false;
                }
                let route = &self.game.routes[self.game.key];
                self.game.drive.dispatch(route);
                self.game.drive.ato.is_some()
            }
            // Drop every held key, drag and repeat (modal sheets, view
            // switches): nothing keeps powering after the UI changes.
            "release" => {
                self.release_inputs();
                true
            }
            // Map: select a station, confirm a new trip, or close, each on
            // its own; pinch/pan never pick.
            "map_select" => match (cmd["route"].as_u64(), cmd["stop"].as_u64()) {
                (Some(route), Some(stop)) if self.game.drive.map.is_some() => {
                    let (route, stop) = (route as usize, stop as usize);
                    if route >= self.game.routes.len()
                        || stop >= self.game.routes[route].stops.len()
                    {
                        return false;
                    }
                    self.game.pick_station(route, stop);
                    self.game.selection == (route, stop)
                }
                _ => false,
            },
            "map_confirm" if self.game.drive.map.is_some() => {
                self.tap(KeyCode::Enter);
                self.game.drive.map.is_none() && !self.game.drive.menu
            }
            "reverser" => match cmd["value"].as_i64() {
                Some(v) if self.driving() => {
                    self.game.drive.set_direction(v.clamp(-1, 1) as i8);
                    self.game.drive.reverser == v.clamp(-1, 1) as i8
                }
                _ => false,
            },
            "pause" => match on("on") {
                Some(true) if self.driving() => {
                    self.game.open_pause();
                    true
                }
                Some(false) if self.game.drive.pause_menu.is_some() || self.game.drive.paused => {
                    self.game.drive.pause_menu = None;
                    self.game.drive.paused = false;
                    true
                }
                _ => false,
            },
            "help" => match on("on") {
                Some(v) if !self.game.drive.menu && self.game.drive.map.is_none() => {
                    self.game.reset_keys();
                    self.game.drive.help = v;
                    true
                }
                _ => false,
            },
            "follow" => match on("on") {
                Some(v) => {
                    self.game.drive.follow = v;
                    self.game.drive.cursor_target = None;
                    true
                }
                None => false,
            },
            // UI tests only, debug builds only: put the train at a speed
            // without driving there. Release builds return false.
            "test_speed" => match cmd["kmh"].as_f64() {
                Some(kmh)
                    if cfg!(debug_assertions)
                        && kmh.is_finite()
                        && self.driving()
                        && !self.game.drive.doors =>
                {
                    self.game.drive.speed = kmh.clamp(0., 198.) / 3.6;
                    true
                }
                _ => false,
            },
            "touch" => match on("on") {
                Some(v) => {
                    self.set_touch(v);
                    true
                }
                None => false,
            },
            _ => false,
        };
        applied
    }

    fn release_inputs(&mut self) {
        self.game.reset_keys();
        self.game.shift = false;
        self.held.clear();
        self.drag = false;
        self.stop_aim();
        if let Some(map) = &mut self.game.drive.map {
            map.drag_distance = None;
        }
    }

    /// Same conditions as `Drive::dispatch` engaging, without toggling.
    fn ato_ready(&self) -> bool {
        let d = &self.game.drive;
        let r = self.route();
        Drive::supports_ato(r)
            && d.ato.is_none()
            && d.reverser == 1
            && d.notch == 0
            && d.speed == 0.
            && d.traction_ready()
            && !d.paused
            && d.nearby(r)
                .is_some_and(|stop| r.stops.iter().any(|s| s.serve && s.d > stop.d))
    }

    fn driving(&self) -> bool {
        let d = &self.game.drive;
        !d.menu && !d.help && d.map.is_none() && !self.game.startup
    }

    // ---- Settings -------------------------------------------------------

    pub(crate) fn render_options(&self) -> Value {
        let settings = self.renderer.settings();
        let options: Vec<Value> = Renderer::render_options()
            .iter()
            .map(|o| {
                let current = settings.get(o.id).unwrap_or(o.values[0]);
                let index = o.values.iter().position(|&v| v == current).unwrap_or(0);
                let choices: Vec<String> = match o.kind {
                    OptionKind::Toggle => vec!["끔".into(), "켬".into()],
                    OptionKind::Choice => o
                        .values
                        .iter()
                        .map(|&v| match (o.id, v) {
                            (_, 0) => "끔".into(),
                            ("msaa", v) => format!("{v}x"),
                            (_, v) => v.to_string(),
                        })
                        .collect(),
                };
                json!({
                    "id": o.id,
                    "title": o.title,
                    "kind": match o.kind { OptionKind::Toggle => "toggle", OptionKind::Choice => "choice" },
                    "choices": choices,
                    "values": o.values,
                    "value": index,
                })
            })
            .collect();
        Value::Array(options)
    }

    /// `value` is 0/1 for toggles and an index for choices. Returns the
    /// applied index, or -1 for an unknown id or index.
    pub(crate) fn set_render_option(&mut self, id: &str, value: i32) -> i32 {
        let Some(option) = Renderer::render_options().iter().find(|o| o.id == id) else {
            return -1;
        };
        let Some(&raw) = usize::try_from(value)
            .ok()
            .and_then(|i| option.values.get(i))
        else {
            return -1;
        };
        let Some(applied) = self.renderer.set_option(id, raw) else {
            return -1;
        };
        self.wake();
        option
            .values
            .iter()
            .position(|&v| v == applied)
            .map_or(-1, |i| i as i32)
    }

    pub(crate) fn recommended_render_scale(&self) -> f32 {
        self.renderer.recommended_settings(self.native_pixels).1
    }

    pub(crate) fn set_audio(&mut self, volume: f32, muted: bool) {
        let volume = if volume.is_finite() {
            volume.clamp(0., 1.)
        } else {
            1.
        };
        self.volume = volume;
        self.game.drive.muted = muted;
        if let Some(audio) = &mut self.audio {
            audio.set_volume(volume);
        }
        if let Some(pa) = &mut self.pa {
            pa.set_volume(volume);
        }
        self.last_traction = None;
        self.wake();
    }

    pub(crate) fn set_hud_visible(&mut self, visible: bool) {
        self.game.drive.hud = visible;
        self.wake();
    }

    // ---- Session restoration --------------------------------------------

    pub(crate) fn snapshot(&self) -> Option<Value> {
        let g = &self.game;
        if g.startup {
            return None;
        }
        let d = &g.drive;
        Some(json!({
            "v": 1,
            "code": self.route().code,
            "dir": self.route().dir,
            "position": d.position,
            "speed": d.speed,
            "departure": d.departure,
            "clock": d.clock,
            "reverser": d.reverser,
            "doors": d.doors,
            "view": d.camera_index(),
            "hud": d.hud,
            "muted": d.muted,
            "follow": d.follow,
            "lights": d.lights,
        }))
    }

    pub(crate) fn restore(&mut self, s: &Value) -> bool {
        if s["v"].as_u64() != Some(1) {
            return false;
        }
        let (Some(code), Some(dir)) = (s["code"].as_str(), s["dir"].as_i64()) else {
            return false;
        };
        let routes = self.game.routes.clone();
        let Some(key) = routes
            .iter()
            .position(|r| r.code == code && i64::from(r.dir) == dir)
        else {
            return false;
        };
        let route = &routes[key];
        let position = s["position"]
            .as_f64()
            .filter(|p| p.is_finite())
            .unwrap_or(0.);
        let position = position.clamp(0., route.length as f64);
        let index = route.nearest_departure(position);
        let mut drive = Drive::new(&route.stops[index]);
        if let Some(m) = s["departure"].as_u64().filter(|&m| m < 1440) {
            drive.start_time(m as u16);
        }
        drive.position = position;
        // Resume stopped with the brake applied: never restart a moving train
        // without the driver.
        drive.speed = 0.;
        drive.power(-9);
        if let Some(clock) = s["clock"].as_f64().filter(|c| c.is_finite()) {
            drive.clock = clock;
        }
        if let Some(r) = s["reverser"].as_i64() {
            drive.reverser = r.clamp(-1, 1) as i8;
        }
        let view = s["view"].as_u64().map_or(0, |v| (v as usize).min(7));
        drive.select_camera(route, view);
        for (field, slot) in [
            ("hud", &mut drive.hud),
            ("muted", &mut drive.muted),
            ("follow", &mut drive.follow),
            ("lights", &mut drive.lights),
        ] {
            if let Some(v) = s[field].as_bool() {
                *slot = v;
            }
        }
        drive.menu = false;
        drive.paused = true;
        drive.pause_menu = Some(0);
        let sampled = self.game.sampled_traction;
        self.game = Game::new(routes, key, index, drive, sampled, false);
        self.sync_touch();
        true
    }
}

/// Route catalog for native pickers, matching the web selector (main.ts,
/// network.ts, stock.ts). Units are metres; map coordinates are the shared
/// network map projection (east +x, south +y). Broken samples repeat the
/// previous stop so distances stay monotonic and pins never jump to 0,0.
pub(crate) fn catalog_routes(routes: &[Route], courses: &[MapCourse]) -> Vec<Value> {
    routes
        .iter()
        .enumerate()
        .map(|(key, r)| {
            let course = courses.get(key);
            let stations = course.map_or(&[][..], |c| &c.stations[..]);
            let chainage: Vec<f32> = course.map_or_else(Vec::new, |c| c.map_chainage().collect());
            // Fall back to the driving chainage when the map has no row.
            let first_drive = r.stops.first().map_or(0., |s| s.d);
            let first_map = chainage.first().copied().filter(|d| d.is_finite());
            let mut last = (0f64, None::<Vec2>);
            let stops: Vec<Value> = r
                .stops
                .iter()
                .enumerate()
                .map(|(index, s)| {
                    let distance = match (chainage.get(index), first_map) {
                        (Some(&d), Some(first)) if d.is_finite() => (d - first).abs() as f64,
                        _ => (s.d - first_drive) as f64,
                    };
                    let distance = if distance.is_finite() {
                        distance.max(last.0)
                    } else {
                        last.0
                    };
                    let pin = stations
                        .get(index)
                        .copied()
                        .filter(|p| p.is_finite())
                        .or(last.1);
                    last = (distance, pin);
                    let mut stop = json!({
                        "index": index,
                        "code": s.code,
                        "name": s.name,
                        "english": s.english,
                        "serve": s.serve,
                        // The last stop of a direction is never a departure.
                        "departure": s.serve && index + 1 < r.stops.len(),
                        "distance": distance,
                    });
                    if let Some(p) = pin {
                        stop["map_x"] = json!(p.x);
                        stop["map_y"] = json!(p.y);
                    }
                    stop
                })
                .collect();
            let path: Vec<[f32; 2]> = course
                .map_or(&[][..], |c| c.overview())
                .iter()
                .filter(|p| p.is_finite())
                .map(|p| p.to_array())
                .collect();
            json!({
                "key": key,
                "code": r.code,
                "dir": r.dir,
                "name": r.name,
                "title": r.title,
                "default_stop": r.default_stop,
                "color": r.color & 0xff_ffff,
                "model": r.model,
                "cars": r.cars.max(1),
                "length": if last.0 > 0. { last.0 } else { r.length.max(0.) as f64 },
                "operator": r.operator,
                "path": if path.len() >= 2 { path } else { Vec::new() },
                "stops": stops,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Web selector fields for every directional route (no Metal needed).
    #[test]
    fn catalog_matches_web_selector() {
        let routes = Route::catalog();
        let data = MapData::shared(&routes);
        let list = catalog_routes(&routes, &data.courses);
        assert_eq!(list.len(), 76);
        let codes: HashSet<_> = list.iter().map(|r| r["code"].as_str().unwrap()).collect();
        assert_eq!(codes.len(), 38);
        assert!(codes.contains("K9X") && codes.contains("K2S") && codes.contains("K1G"));
        let db: Value =
            serde_json::from_str(include_str!("../../../../public/data/seoul.json")).unwrap();
        for (r, route) in list.iter().zip(routes.iter()) {
            let code = r["code"].as_str().unwrap();
            let color = r["color"].as_u64().unwrap();
            assert!(color > 0 && color <= 0xff_ffff, "{code}");
            assert_eq!(color as u32, route.color);
            assert!(!r["model"].as_str().unwrap().is_empty(), "{code}");
            assert!(!r["operator"].as_str().unwrap().is_empty(), "{code}");
            assert!(r["cars"].as_u64().unwrap() >= 1);
            assert!(r["path"].as_array().unwrap().len() >= 2, "{code}");
            let stops = r["stops"].as_array().unwrap();
            let distance = |s: &Value| s["distance"].as_f64().unwrap();
            assert_eq!(distance(&stops[0]), 0.);
            assert!(
                stops.windows(2).all(|w| distance(&w[0]) < distance(&w[1])),
                "{code}"
            );
            assert_eq!(
                r["length"].as_f64().unwrap(),
                distance(stops.last().unwrap())
            );
            // English names come from the same seoul.json label row.
            let labels = db[if code == "K9X" { "K9" } else { code }]["stops"]
                .as_array()
                .unwrap();
            for s in stops {
                assert!(
                    s["map_x"].as_f64().unwrap().is_finite()
                        && s["map_y"].as_f64().unwrap().is_finite()
                );
                let row = labels
                    .iter()
                    .find(|l| l[0] == s["code"] && l[1] == s["name"])
                    .unwrap_or_else(|| panic!("{code} {}", s["name"]));
                assert_eq!(s["english"], row[2], "{code} {}", s["name"]);
                assert!(!s["english"].as_str().unwrap().is_empty());
            }
            // K9X boards at express stations only (network.ts boardable).
            if code == "K9X" {
                assert!(stops.iter().any(|s| !s["serve"].as_bool().unwrap()));
            }
        }
        // Web distances: forward = web stop.d, reverse = length - web stop.d.
        let k2 = list
            .iter()
            .find(|r| r["code"] == "K2" && r["dir"] == 1)
            .unwrap();
        assert!((k2["length"].as_f64().unwrap() - 49_037.2).abs() < 1.);
        // K6 runs the Eungam loop one way, so its directions differ.
        for pair in list.chunks_exact(2).filter(|p| p[0]["code"] != "K6") {
            let (a, b) = (&pair[0]["stops"], &pair[1]["stops"]);
            let length = pair[0]["length"].as_f64().unwrap();
            assert!((length - pair[1]["length"].as_f64().unwrap()).abs() < 1e-3);
            let n = a.as_array().unwrap().len();
            for i in 0..n {
                let (fwd, rev) = (&a[i], &b[n - 1 - i]);
                assert_eq!(fwd["code"], rev["code"]);
                let sum = fwd["distance"].as_f64().unwrap() + rev["distance"].as_f64().unwrap();
                assert!((sum - length).abs() < 1e-2, "{}", pair[0]["code"]);
                assert_eq!(fwd["map_x"], rev["map_x"]);
            }
        }
    }

    /// Without map rows the catalog still yields monotonic driving distances
    /// and leaves out pins and paths instead of placing them at the origin.
    #[test]
    fn catalog_falls_back_without_map() {
        let routes = Route::catalog();
        for (r, route) in catalog_routes(&routes, &[]).iter().zip(routes.iter()) {
            let stops = r["stops"].as_array().unwrap();
            assert!(stops.iter().all(|s| s.get("map_x").is_none()));
            assert!(r["path"].as_array().unwrap().is_empty());
            let last = stops.last().unwrap()["distance"].as_f64().unwrap();
            let span = (route.stops.last().unwrap().d - route.stops[0].d) as f64;
            assert!((last - span).abs() < 1e-3);
            assert_eq!(r["length"].as_f64().unwrap(), last);
        }
    }

    fn host(args: &[&str], w: u32, h: u32, scale: f64) -> Host {
        let launch = crate::cli::configure(args.iter().map(|s| s.to_string())).unwrap();
        Host::new(launch, SurfaceSource::Offscreen, w, h, scale).unwrap()
    }

    fn save(h: &mut Host, dir: &std::path::Path, name: &str) {
        h.frame(1.);
        let g = &h.game;
        let path = dir.join(format!("{name}.png"));
        h.renderer.invalidate_ui();
        h.renderer
            .draw(&g.routes, g.key, &g.drive, g.selection, Some(&path), None);
    }

    /// Writes touch HUD scenes for review:
    /// SEOUL_TOUCH_CAPTURE=dir cargo test --release metal_touch_hud_scenes -- --ignored
    #[test]
    #[ignore = "set SEOUL_TOUCH_CAPTURE to capture touch HUD layouts on Metal"]
    fn metal_touch_hud_scenes() {
        let dir = std::path::PathBuf::from(std::env::var("SEOUL_TOUCH_CAPTURE").unwrap());
        std::fs::create_dir_all(&dir).unwrap();
        // iPhone 667×375 pt @3x at render scale 0.7, notch sides and a
        // 64 pt mode dock; iPad 1180×820 pt @2x at 0.85.
        for (device, w, h, scale, safe, overlay) in [
            (
                "phone",
                1401,
                788,
                2.1,
                [0., 47., 21., 47.],
                [64., 0., 0., 0.],
            ),
            (
                "pad",
                2006,
                1394,
                1.7,
                [24., 0., 20., 0.],
                [68., 0., 0., 0.],
            ),
            // The UI's representative control bands (not measured).
            ("se-narrow", 1401, 788, 2.1, [0.; 4], [114., 188., 0., 282.]),
            (
                "se-compact",
                1401,
                788,
                2.1,
                [0.; 4],
                [114., 188., 0., 100.],
            ),
            // iPhone SE 667×375 pt @2x at 0.7 and the UI's computed bands.
            ("se-short", 934, 525, 1.4, [0.; 4], [122., 0., 174., 104.]),
            // iPhone 844×390 pt @3x at 0.7 in flight.
            (
                "phone-fly",
                1772,
                819,
                2.1,
                [0., 47., 21., 47.],
                [68., 0., 174., 174.],
            ),
            (
                "pad-portrait",
                1394,
                2006,
                1.7,
                [24., 0., 20., 0.],
                [160., 0., 334., 0.],
            ),
            // Full-height native selector/pause panel, and a cab with only
            // 38 pt left between the bands (large-button SE layout).
            ("se-full", 934, 525, 1.4, [0.; 4], [0., 0., 375., 0.]),
            ("se-38pt", 934, 525, 1.4, [0.; 4], [160., 0., 177., 104.]),
        ] {
            let mut x = host(
                &["--route", "K3", "--station", "옥수", "--mute", "--touch"],
                w,
                h,
                scale,
            );
            x.resize(w, h, scale, safe);
            x.set_overlay(overlay);
            save(&mut x, &dir, &format!("{device}-cab"));
            assert!(x.command(&json!({"cmd": "view", "view": "chase"})));
            save(&mut x, &dir, &format!("{device}-chase"));
            assert!(x.command(&json!({"cmd": "pause", "on": true})));
            save(&mut x, &dir, &format!("{device}-pause"));
            assert!(x.command(&json!({"cmd": "pause", "on": false})));
            assert!(x.command(&json!({"cmd": "map", "open": true})));
            save(&mut x, &dir, &format!("{device}-map"));
            let mut s = host(&["--touch"], w, h, scale);
            s.resize(w, h, scale, safe);
            s.set_overlay(overlay);
            save(&mut s, &dir, &format!("{device}-selector"));
        }
    }

    /// EB, refused traction, inactive pause and map independence.
    #[test]
    #[ignore = "requires Metal and the public scenery data"]
    fn metal_touch_safety_rules() {
        let mut x = host(&["--route", "K2", "--mute", "--touch"], 640, 360, 1.);
        x.frame(0.);
        // Buzzer or open doors: W is refused and nothing is queued.
        assert!(!x.game.drive.traction_ready());
        x.key(KeyCode::KeyW, true, 0);
        assert!(x.game.hold.is_none() && x.game.drive.notch <= 0);
        x.key(KeyCode::KeyW, false, 0);
        assert!(!x.command(&json!({"cmd": "notch", "value": 2})));
        assert!(!x.command(&json!({"cmd": "dispatch"})));
        for i in 1..=600 {
            x.frame(i as f64 / 60.);
        }
        assert!(x.game.drive.notch <= 0 && x.game.drive.ato.is_none());
        // EB is one press and cancels any hold.
        x.key(KeyCode::KeyS, true, 0);
        x.key(KeyCode::Digit1, true, 0);
        assert_eq!(x.game.drive.notch, -9);
        assert!(x.game.hold.is_none());
        x.key(KeyCode::Digit1, false, 0);
        // Lever commands: stale gestures and EB→power are refused.
        assert!(!x.command(&json!({"cmd": "notch", "value": -3, "from": -5})));
        assert_eq!(x.game.drive.notch, -9);
        assert!(!x.command(&json!({"cmd": "notch", "value": 1})));
        assert!(x.command(&json!({"cmd": "notch", "value": -4, "from": -9})));
        assert_eq!(x.game.drive.notch, -4);
        // A held key is dropped by release and by leaving the app.
        x.key(KeyCode::ArrowLeft, true, 0);
        assert!(x.command(&json!({"cmd": "release"})));
        assert!(!x.game.left && x.held.is_empty());
        x.set_active(false);
        assert!(x.game.drive.paused && x.game.drive.pause_menu.is_some());
        x.set_active(true);
        x.frame(20.);
        assert!(x.game.drive.paused, "returning never resumes by itself");
        assert_eq!(x.state()["screen"], "paused");
        assert!(x.command(&json!({"cmd": "pause", "on": false})));
        // Follow mode: a held touch aims; hover-less moves do nothing;
        // lifting or cancelling clears the aim target.
        assert!(x.command(&json!({"cmd": "follow", "on": true})));
        x.pointer(1, 600., 50.);
        assert!(x.game.drive.cursor_target.is_none());
        x.pointer(0, 600., 50.);
        assert!(x.game.drive.cursor_target.is_some());
        x.pointer(3, 600., 50.);
        assert!(x.game.drive.cursor_target.is_none());
        // Aiming at the left edge turns the eye left and keeps it there.
        x.pointer(0, 50., 200.);
        for _ in 0..30 {
            x.frame(x.previous.unwrap_or(0.) + 1. / 30.);
        }
        x.pointer(2, 50., 200.);
        let yaw = x.state()["yaw"].as_f64().unwrap();
        assert!(yaw < -2., "yaw {yaw}");
        x.frame(x.previous.unwrap_or(0.) + 0.5);
        let kept = x.state()["yaw"].as_f64().unwrap();
        assert!((kept - yaw).abs() < 0.5, "lifting keeps the gaze");
        // A pause opened mid-gesture ends the aim; menus never start one.
        x.pointer(0, 600., 50.);
        assert!(x.game.drive.cursor_target.is_some());
        assert!(x.command(&json!({"cmd": "pause", "on": true})));
        x.pointer(1, 700., 50.);
        assert!(!x.aiming && x.game.drive.cursor_target.is_none());
        x.pointer(2, 700., 50.);
        x.pointer(0, 600., 50.);
        assert!(!x.aiming && x.game.drive.cursor_target.is_none());
        x.pointer(2, 600., 50.);
        assert!(x.command(&json!({"cmd": "pause", "on": false})));
        // Leaving the app or switching views drops a held aim.
        x.pointer(0, 600., 50.);
        assert!(x.aiming);
        assert!(x.command(&json!({"cmd": "view", "view": "front"})));
        assert!(!x.aiming && x.game.drive.cursor_target.is_none());
        assert!(x.command(&json!({"cmd": "view", "view": "cab"})));
        assert!(x.command(&json!({"cmd": "follow", "on": true})));
        x.pointer(0, 600., 50.);
        assert!(x.aiming);
        x.set_active(false);
        assert!(!x.aiming && x.game.drive.cursor_target.is_none());
        x.set_active(true);
        assert!(x.command(&json!({"cmd": "pause", "on": false})));
        assert!(x.command(&json!({"cmd": "follow", "on": false})));
        // Map: selecting, closing and starting are separate.
        assert!(x.command(&json!({"cmd": "map", "open": true})));
        let key = x.game.key;
        let stop = x.game.routes[key].default_stop + 1;
        assert!(x.command(&json!({"cmd": "map_select", "route": key, "stop": stop})));
        assert!(x.game.drive.map.is_some(), "selecting does not start");
        assert!(x.command(&json!({"cmd": "map", "open": false})));
        assert_eq!(x.game.key, key);
        assert!(x.command(&json!({"cmd": "map", "open": true})));
        assert!(x.command(&json!({"cmd": "map_select", "route": key, "stop": stop})));
        assert!(x.command(&json!({"cmd": "map_confirm"})));
        assert_eq!(
            x.game.drive.position,
            x.game.routes[key].stops[stop].d as f64
        );
    }

    /// Split (twin) handles never go from brake straight to power.
    #[test]
    #[ignore = "requires Metal and the public scenery data"]
    fn metal_twin_handle_passes_neutral() {
        let routes = Route::catalog();
        let r = routes
            .iter()
            .find(|r| r.twin)
            .expect("a split-handle route");
        let (code, dir) = (r.code.clone(), r.dir.to_string());
        let mut x = host(
            &[
                "--route",
                &code,
                "--direction",
                &dir,
                "--mute",
                "--speed",
                "30",
            ],
            320,
            180,
            1.,
        );
        assert!(x.game.drive.traction_ready());
        assert!(x.command(&json!({"cmd": "notch", "value": -3})));
        assert!(!x.command(&json!({"cmd": "notch", "value": 2})));
        assert_eq!(x.game.drive.notch, -3);
        assert!(x.command(&json!({"cmd": "notch", "value": 0})));
        assert!(x.command(&json!({"cmd": "notch", "value": 2})));
    }

    /// Touch HUDs draw no buttons, so taps on the old button spots are inert,
    /// while the desktop click path is untouched.
    #[test]
    #[ignore = "requires Metal and the public scenery data"]
    fn metal_touch_taps_do_not_hit_hidden_hud_buttons() {
        let mut x = host(&["--touch"], 1280, 720, 1.);
        assert!(x.game.drive.menu && x.game.drive.touch.is_some());
        let before = x.game.selection;
        // Desktop "다음 노선 →" button centre.
        x.pointer(0, 447., 319.);
        x.pointer(2, 447., 319.);
        assert_eq!(x.game.selection, before);
        x.set_touch(false);
        assert!(x.game.drive.touch.is_none());
        x.pointer(0, 447., 319.);
        x.pointer(2, 447., 319.);
        assert_ne!(x.game.selection, before);
    }

    /// A map tap picks the station under it; the same touch cancelled
    /// (a pinch starting) neither picks nor pans.
    #[test]
    #[ignore = "requires Metal and the public scenery data"]
    fn metal_map_cancel_is_not_a_tap() {
        let mut x = host(&["--touch", "--route", "K5M"], 1280, 720, 1.);
        assert!(x.command(&json!({"cmd": "map", "open": true})));
        let key = x.game.key;
        let candidate = x.game.selection.1 + 1;
        let map = x.game.drive.map.as_mut().unwrap();
        map.view.locate(map.data, key, candidate);
        let (dx, dy) = hud::map_point(1280, 720, 640., 367.);
        assert!((dx - 640.).abs() < 1e-6 && (dy - 367.).abs() < 1e-6);
        let hit = hud::route_map::hit(&x.game.routes, map.data, &map.view, 640., 367.);
        assert_eq!(hit, Some((key, candidate)));
        let before = x.game.selection;
        let view = format!("{:?}", map.view);
        // Down, a small move under the tap slop, then cancel.
        x.pointer(0, 640., 367.);
        x.pointer(1, 642., 368.);
        let moved = format!("{:?}", x.game.drive.map.as_ref().unwrap().view);
        x.pointer(3, 642., 368.);
        let map = x.game.drive.map.as_ref().unwrap();
        assert!(map.drag_distance.is_none() && !x.drag && !x.aiming);
        assert_eq!(x.game.selection, before, "cancel picks nothing");
        assert_eq!(format!("{:?}", map.view), moved, "cancel does not pan");
        // A later move without a touch down does not pan either.
        x.pointer(1, 700., 400.);
        let map = x.game.drive.map.as_ref().unwrap();
        assert_eq!(format!("{:?}", map.view), moved);
        // The same gesture lifted is a tap and picks the station.
        let map = x.game.drive.map.as_mut().unwrap();
        map.view.locate(map.data, key, candidate);
        assert_eq!(format!("{:?}", map.view), view);
        x.pointer(0, 640., 367.);
        x.pointer(2, 640., 367.);
        assert_eq!(x.game.selection, (key, candidate), "a tap picks");
        assert!(x.game.drive.map.is_some(), "picking does not start");
    }

    #[test]
    fn aim_points_match_the_desktop_mapping() {
        let at = |x, y| aim_point(PhysicalPosition::new(x, y), 800, 600);
        assert_eq!(at(400., 300.), (0., 0.));
        assert_eq!(at(0., 0.), (-1., 1.));
        assert_eq!(at(800., 600.), (1., -1.));
        assert!(at(160., 300.).0 < 0., "left of centre looks left");
        assert_eq!(aim_point(PhysicalPosition::new(0., 0.), 0, 0), (-1., 1.));
    }

    #[test]
    fn notch_and_clock_labels() {
        assert_eq!(notch_label(-9), "EB");
        assert_eq!(notch_label(-3), "B3");
        assert_eq!(notch_label(0), "N");
        assert_eq!(notch_label(5), "P5");
        assert_eq!(clock_text(12. * 60. + 7.), "12:07");
        assert_eq!(clock_text(1441.), "00:01");
    }
}
