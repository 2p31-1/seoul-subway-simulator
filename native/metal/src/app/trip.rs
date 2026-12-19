//! Connects the window to the web game. While a page is present it decides
//! everything about the trip, and `Drive` only displays its state. The old
//! selector, map and help remain as screens in front of a frozen page until
//! the web interface itself is drawn.
use super::{Game, KeyCode, hud};
use crate::sim::page::{Modifiers, Page, Setup, wall_clock};
use crate::{Route, audio::Sound, scenery};
use KeyCode::*;
use std::{cell::Cell, path::PathBuf, rc::Rc, sync::Arc};

/// Native route and chainage whose terrain the detached cameras stand on.
type Anchor = Rc<Cell<(usize, f32)>>;

pub(crate) struct Link {
    pub page: Page,
    anchor: Anchor,
    /// Opened by the first tick. Muted runs never do.
    sound: Option<Sound>,
    #[cfg(feature = "web-oracle")]
    muted: bool,
}

pub(super) fn settings() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join("Library/Application Support/seoul-subway-simulator/settings.json"),
    )
}

impl Link {
    /// `muted` runs are silent and leave the saved settings alone.
    pub fn open(routes: &Arc<Vec<Route>>, muted: bool) -> Result<Self, String> {
        // The earlier iOS screens keep their own driving model.
        if cfg!(target_os = "ios") {
            return Err("iOS의 이전 화면은 웹 운행 코드를 쓰지 않습니다.".into());
        }
        let data = crate::data_path("");
        let public = data.parent().ok_or("자료 폴더를 찾지 못했습니다.")?;
        let setup = if muted {
            Setup::new(public, None).prefer(r#"{"muted":true}"#)
        } else {
            Setup::new(public, settings())
        };
        let page = Page::new(setup)?;
        let anchor = Anchor::default();
        let (at, routes) = (anchor.clone(), routes.clone());
        page.set_ground(move |x, z| {
            let (key, d) = at.get();
            f64::from(scenery::ground_at(&routes[key], d, x as f32, z as f32))
        });
        Ok(Self {
            page,
            anchor,
            sound: None,
            #[cfg(feature = "web-oracle")]
            muted,
        })
    }

    #[cfg(feature = "web-oracle")]
    /// Pass the page's sound on, and the progress of the voice back.
    fn hear(&mut self) {
        let (messages, tunes) = match self.page.sounds() {
            Ok(sounds) => sounds,
            Err(e) => return eprintln!("{e}"),
        };
        if self.muted {
            return;
        }
        let sound = self.sound.get_or_insert_with(Sound::new);
        sound.hold(false);
        sound.play(&messages, &tunes);
        for call in sound.replies() {
            if let Err(e) = self.page.run(&call) {
                eprintln!("{e}");
            }
        }
    }

    /// No ticks follow for now.
    fn hold_sound(&self) {
        if let Some(sound) = &self.sound {
            sound.hold(true);
        }
    }
}

impl Game {
    /// Run the trip on the web code from now on.
    pub(super) fn connect(&mut self) {
        self.link = Link::open(&self.routes, self.drive.muted)
            .inspect_err(|e| eprintln!("웹 운행 코드를 시작하지 못해 기본 운전만 제공합니다.\n{e}"))
            .ok();
    }

    /// Begin at the selected stop. Keeps the previous trip on failure.
    pub(super) fn depart(&mut self) {
        let Some(link) = &mut self.link else { return };
        let (key, stop) = self.selection;
        let r = &self.routes[key];
        link.anchor.set((key, r.stops[stop].d));
        let minutes = self.drive.menu_minutes;
        link.page.set(
            "#start-time",
            &format!("{:02}:{:02}", minutes / 60, minutes % 60),
        );
        if let Err(e) = link.page.depart(&r.code, r.dir, &r.stops[stop].code) {
            eprintln!("{e}");
        }
        self.reflect(0.);
    }

    /// Advance the page by real seconds and display the result.
    pub(super) fn tick_page(&mut self, dt: f64) {
        let Some(link) = &mut self.link else { return };
        if self.drive.menu || self.drive.help {
            return link.hold_sound();
        }
        if let Err(e) = link.page.tick(dt, wall_clock()) {
            eprintln!("{e}");
        }
        #[cfg(feature = "web-oracle")]
        link.hear();
        self.reflect(dt);
    }

    fn reflect(&mut self, dt: f64) {
        let Some(link) = &self.link else { return };
        let s = &link.page.status;
        let Some(trip) = &s.trip else { return };
        // A junction button can continue on another service.
        if let Some(key) = self
            .routes
            .iter()
            .position(|r| r.code == trip.line && r.dir == trip.dir)
        {
            self.key = key;
        }
        let running = s.stage.as_deref() == Some("on");
        let simulated = if running { dt * s.rate } else { 0. };
        self.drive.mirror(s, &self.routes[self.key], simulated);
        link.anchor.set((self.key, self.drive.camera_chainage()));
        self.drive.pause_menu = if running {
            None
        } else {
            self.drive.pause_menu.or(Some(0))
        };
    }

    pub(super) fn page_running(&self) -> bool {
        self.link
            .as_ref()
            .is_some_and(|l| l.page.status.stage.as_deref() == Some("on"))
    }

    fn resume(&mut self) {
        let Some(link) = &self.link else { return };
        match link.page.status.stage.as_deref() {
            // The trip is over: go back, or start again after a derailment.
            Some("finish") if !link.page.text("[data-act=turn]").is_empty() => {
                link.page.click("[data-act=turn]")
            }
            Some("finish") => link.page.click("[data-act=restart]"),
            _ => link.page.tap("Escape"),
        }
    }

    /// Returns whether the key was for the page.
    pub(super) fn page_key(&mut self, k: KeyCode, pressed: bool, repeat: bool) -> bool {
        let Some(link) = &self.link else { return false };
        if !pressed {
            link.page
                .key(&format!("{k:?}"), false, false, self.modifiers);
            return true;
        }
        if self.drive.menu || self.drive.map.is_some() || self.drive.help {
            return false;
        }
        // These open native screens. The web has no Tab or F1 shortcut.
        if matches!(k, Tab | F1 | KeyG) {
            link.page.blur();
            return false;
        }
        if let Some(focus) = self.drive.pause_menu {
            match k {
                Escape | KeyP => self.resume(),
                Enter | NumpadEnter | Space => self.page_action(focus),
                ArrowUp | ArrowLeft => {
                    self.drive.pause_menu = Some((focus + hud::PAUSE_COUNT - 1) % hud::PAUSE_COUNT)
                }
                ArrowDown | ArrowRight => {
                    self.drive.pause_menu = Some((focus + 1) % hud::PAUSE_COUNT)
                }
                _ => link
                    .page
                    .key(&format!("{k:?}"), true, repeat, self.modifiers),
            }
            return true;
        }
        link.page
            .key(&format!("{k:?}"), true, repeat, self.modifiers);
        true
    }

    /// Entries of the native pause menu, in the order of hud/pause.rs.
    pub(super) fn page_action(&mut self, action: usize) {
        let code = match action {
            2 => return self.keyboard(Tab, true, false),
            4 => return self.keyboard(KeyG, true, false),
            5 => return self.keyboard(F1, true, false),
            1 => Some("Digit9"),
            3 => Some("KeyH"),
            6 => Some("KeyY"),
            7 => Some("Digit2"),
            8 => Some("Digit6"),
            9 => Some("Digit5"),
            10 => Some("Digit8"),
            11 => Some("Digit4"),
            12 => Some("Digit3"),
            13 => Some("Digit9"),
            14 => Some("Digit0"),
            _ => None,
        };
        self.resume();
        if let (Some(code), Some(link)) = (code, &self.link) {
            link.page.tap(code);
        }
    }
}

impl Game {
    /// A view chosen on the command line, by Drive::select_camera index.
    pub(super) fn page_view(&mut self, index: usize) {
        const DIGITS: [&str; 8] = [
            "Digit2", "Digit6", "Digit5", "Digit8", "Digit4", "Digit3", "Digit9", "Digit0",
        ];
        if let Some(link) = &self.link
            && index > 0
        {
            link.page.tap(DIGITS[index]);
        }
    }
    pub(super) fn page_resize(&self, size: winit::dpi::PhysicalSize<u32>, scale: f64) {
        if let Some(link) = &self.link
            && size.height > 0
        {
            let size = size.to_logical::<f64>(scale);
            link.page.resize(size.width, size.height, scale);
        }
    }
    /// The page pauses in a hidden window, which is not redrawn.
    pub(super) fn page_visible(&self, visible: bool) {
        if let Some(link) = &self.link {
            if let Err(e) = link.page.run(&format!("game.visibility({visible})")) {
                eprintln!("{e}");
            }
            if !visible {
                link.hold_sound();
            }
        }
    }
    pub(super) fn page_pointer(&self, event: &str, x: f64, y: f64, pressed: bool) {
        if let Some(link) = &self.link {
            link.page.pointer(event, x, y, pressed);
        }
    }
    pub(super) fn page_wheel(&self, x: f64, y: f64, dx: f64, dy: f64) {
        if let Some(link) = &self.link {
            link.page.wheel(x, y, dx, dy, self.modifiers);
        }
    }
}

pub(super) fn modifiers(state: winit::keyboard::ModifiersState) -> Modifiers {
    Modifiers {
        shift: state.shift_key(),
        control: state.control_key(),
        alt: state.alt_key(),
        command: state.super_key(),
    }
}

#[cfg(all(test, feature = "web-oracle"))]
mod tests;
