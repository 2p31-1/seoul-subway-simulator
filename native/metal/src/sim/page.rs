//! The web game (js/game) running in JavaScriptCore. Operation, input and
//! cameras come from there. Rust supplies time, input events and files, and
//! reads the state back after every tick.
#[cfg(feature = "web-oracle")]
use crate::host::jsc;
#[cfg(not(feature = "web-oracle"))]
#[path = "no_engine.rs"]
mod jsc;
use jsc::{Engine, Ref};
use serde::Deserialize;
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(feature = "web-oracle")]
static BUNDLE: &str = include_str!(concat!(env!("OUT_DIR"), "/game.js"));
#[cfg(not(feature = "web-oracle"))]
static BUNDLE: &str = "";

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// select, loading or trip.
    pub screen: String,
    /// on, pause, route or finish while a trip is displayed.
    pub stage: Option<String>,
    pub rate: f64,
    pub hud_hidden: bool,
    pub preferences: Preferences,
    pub trip: Option<Trip>,
    pub view: Option<Eye>,
    pub toast: Option<String>,
    pub dialog: bool,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    pub muted: bool,
    pub volume: f64,
    pub weather: String,
    pub quality: String,
    pub fps: bool,
    pub mouse_look: bool,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    pub code: String,
    pub name: String,
    pub d: f64,
}
/// Two neighbouring stations of the web course around the train.
#[derive(Clone, Debug, Deserialize)]
pub struct Span {
    pub from: Place,
    pub to: Place,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trip {
    pub line: String,
    pub dir: i32,
    pub mode: String,
    pub phase: String,
    pub position: f64,
    pub speed: f64,
    pub accel: f64,
    pub notch: i32,
    pub reverser: i8,
    /// Opening of the leaves, 0 to 1.
    pub doors: f64,
    pub left: f64,
    pub right: f64,
    pub auto_doors: bool,
    pub buzzer: f64,
    pub dwell: f64,
    pub headlight: bool,
    pub foglight: bool,
    pub ato: bool,
    pub elapsed: f64,
    pub clock: f64,
    pub current: Place,
    pub target: Place,
    pub span: Span,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Eye {
    pub mode: String,
    pub eye: [f64; 3],
    pub quaternion: [f64; 4],
    pub fov: f64,
    pub near: f64,
    pub distance: f64,
    pub detached: bool,
}

type Ground = Box<dyn Fn(f64, f64) -> f64>;
thread_local! {
    static GROUND: RefCell<Option<Ground>> = const { RefCell::new(None) };
}

unsafe extern "C" fn ground(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, _: *mut Ref) -> Ref {
    unsafe {
        let value = |i| {
            if i < n {
                jsc::number(c, *a.add(i))
            } else {
                f64::NAN
            }
        };
        let y = GROUND.with_borrow(|g| g.as_ref().map_or(f64::NAN, |g| g(value(0), value(1))));
        jsc::js_number(c, y)
    }
}

/// Modifier keys as sent with every key and wheel event.
#[derive(Clone, Copy, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub command: bool,
}
impl Modifiers {
    fn bits(self) -> u8 {
        self.shift as u8
            | (self.control as u8) << 1
            | (self.alt as u8) << 2
            | (self.command as u8) << 3
    }
}

pub struct Page {
    engine: Engine,
    /// Milliseconds of the page clock. It stands still while not ticked.
    time: f64,
    settings: Option<PathBuf>,
    pub status: Status,
}

fn quoted(text: &str) -> String {
    // JSON text is a JavaScript expression, including U+2028 since ES2019.
    serde_json::Value::from(text).to_string()
}

pub fn wall_clock() -> f64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(0., |t| t.as_secs_f64() * 1000.)
}

/// How a page starts.
pub struct Setup {
    /// Directory with the public files of the web build.
    pub public: PathBuf,
    /// The part of the web address after "?".
    pub query: String,
    /// Saved preferences: read from here unless `stored` is given, and
    /// written back. None keeps changes in memory.
    pub settings: Option<PathBuf>,
    pub stored: Option<String>,
    /// Milliseconds since 1970 when the page opens.
    pub wall: f64,
    /// Touch screen: the safe area in points, from the top clockwise as in
    /// CSS.
    #[cfg(feature = "web-oracle")]
    pub touch: Option<[f32; 4]>,
}
impl Setup {
    pub fn new(public: &Path, settings: Option<PathBuf>) -> Self {
        Self {
            public: public.to_path_buf(),
            query: String::new(),
            settings,
            stored: None,
            wall: wall_clock(),
            #[cfg(feature = "web-oracle")]
            touch: None,
        }
    }
    /// Preferences as JSON, replacing the saved ones for this run only.
    pub fn prefer(mut self, preferences: &str) -> Self {
        let all = serde_json::json!({ "ts:prefs:v1": preferences });
        self.stored = Some(all.to_string());
        self.settings = None;
        self
    }
}

impl Page {
    /// Operation and cameras only, for the native scenery.
    pub fn new(setup: Setup) -> Result<Self, String> {
        Self::start(setup, BUNDLE, |_| Ok(()))
    }

    /// With the web scene and interface. `install` adds the functions of
    /// the native document before the page runs.
    #[cfg(feature = "web-oracle")]
    pub fn with_scene(
        setup: Setup,
        install: impl FnOnce(&Engine) -> Result<(), String>,
    ) -> Result<Self, String> {
        static LIVE: &str = include_str!(concat!(env!("OUT_DIR"), "/live.js"));
        if !Engine::has_jit() {
            eprintln!(
                "경고: JavaScriptCore JIT가 꺼져 있어 장면 준비가 10배 이상 느립니다. \
                 com.apple.security.cs.allow-jit 권한으로 서명하세요."
            );
        }
        Self::start(setup, LIVE, install)
    }

    fn start(
        setup: Setup,
        bundle: &str,
        install: impl FnOnce(&Engine) -> Result<(), String>,
    ) -> Result<Self, String> {
        let Setup {
            public,
            query,
            settings,
            stored,
            wall,
            ..
        } = setup;
        let stored = stored.unwrap_or_else(|| {
            let saved = settings
                .as_ref()
                .and_then(|p| std::fs::read_to_string(p).ok());
            saved.unwrap_or_default()
        });
        let engine = Engine::new(&public);
        engine.function("height", ground);
        engine.run(
            &format!(
                "native.query={};native.wall={wall};native.stored={};\
                 native.load=()=>native.stored;native.save=s=>{{native.unsaved=s}};\
                 native.ground=(x,z)=>native.height(x,z)",
                quoted(&query),
                quoted(&stored)
            ),
            "native",
        )?;
        install(&engine)?;
        engine.run(bundle, "game.js")?;
        let mut page = Self {
            engine,
            time: 0.,
            settings,
            status: Status::default(),
        };
        // Every file read completes at once. Only promise chains remain.
        for _ in 0..200 {
            page.tick(0.001, wall)?;
            if page.eval("!!document.querySelector('#drive')")? == "true" {
                return Ok(page);
            }
        }
        Err("운행 화면을 준비하지 못했습니다.".into())
    }

    pub fn run(&self, source: &str) -> Result<(), String> {
        self.engine.run(source, "page")
    }
    pub fn eval(&self, source: &str) -> Result<String, String> {
        self.engine.eval_text(source)
    }
    #[cfg(feature = "web-oracle")]
    pub fn bytes(&self, source: &str) -> Result<Vec<u8>, String> {
        self.engine.eval_bytes(source)
    }

    #[cfg(feature = "web-oracle")]
    /// Messages for the sound mixer and the speech service since the last
    /// call, and the samples of the melodies among them.
    pub fn sounds(&self) -> Result<(Vec<serde_json::Value>, crate::audio::Tunes), String> {
        let sounds: Vec<serde_json::Value> = serde_json::from_str(&self.eval("game.sounds()")?)
            .map_err(|e| format!("소리 명령: {e}"))?;
        let mut tunes = Vec::new();
        for id in sounds
            .iter()
            .filter(|m| m["type"] == "music")
            .filter_map(|m| m["id"].as_u64())
        {
            let data = self.bytes(&format!("game.tune({id})"))?;
            let all: Vec<f32> = data
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect();
            let (left, right) = all.split_at(all.len() / 2);
            tunes.push((id, [left.to_vec(), right.to_vec()]));
        }
        Ok((sounds, tunes))
    }

    /// Terrain under the detached cameras, by world x and z.
    pub fn set_ground(&self, sample: impl Fn(f64, f64) -> f64 + 'static) {
        GROUND.set(Some(Box::new(sample)));
    }

    /// Advance by seconds of the page clock and read the state. `wall` is
    /// the time of day in milliseconds since 1970.
    pub fn tick(&mut self, dt: f64, wall: f64) -> Result<(), String> {
        self.time += dt.max(0.) * 1000.;
        self.engine
            .run(&format!("game.tick({},{wall})", self.time), "tick")?;
        self.read()
    }

    fn read(&mut self) -> Result<(), String> {
        let state = self.engine.eval_text("game.state()")?;
        self.status = serde_json::from_str(&state).map_err(|e| format!("운행 상태: {e}"))?;
        if let Some(path) = &self.settings
            && self.engine.eval_text("native.unsaved?1:0")? == "1"
        {
            let text = self.engine.eval_text("native.unsaved")?;
            self.engine.run("native.unsaved=undefined", "native")?;
            let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
            if let Err(e) = folder.and_then(|()| std::fs::write(path, text)) {
                eprintln!("설정을 저장하지 못했습니다: {e}");
            }
        }
        Ok(())
    }

    /// An exception in one event must not end the trip.
    fn send(&self, source: &str) {
        if let Err(e) = self.engine.run(source, "input") {
            eprintln!("운행 입력: {e}");
        }
    }

    /// A physical key by its DOM code, which winit's KeyCode names equal.
    pub fn key(&self, code: &str, down: bool, repeat: bool, modifiers: Modifiers) {
        let bits = modifiers.bits();
        self.send(&format!(
            "game.key({},{down},{repeat},{bits})",
            quoted(code)
        ));
    }
    pub fn tap(&self, code: &str) {
        self.key(code, true, false, Modifiers::default());
        self.key(code, false, false, Modifiers::default());
    }
    /// Mouse on the driving view, in logical pixels.
    pub fn pointer(&self, event: &str, x: f64, y: f64, pressed: bool) {
        let buttons = u8::from(pressed);
        self.send(&format!(
            "game.pointer({},{x},{y},{buttons})",
            quoted(event)
        ));
    }
    pub fn wheel(&self, x: f64, y: f64, dx: f64, dy: f64, modifiers: Modifiers) {
        let bits = modifiers.bits();
        self.send(&format!("game.wheel({x},{y},{dx},{dy},{bits})"));
    }
    pub fn click(&self, selector: &str) {
        self.send(&format!("game.click({})", quoted(selector)));
    }
    pub fn set(&self, selector: &str, value: &str) {
        self.send(&format!("game.set({},{})", quoted(selector), quoted(value)));
    }
    pub fn blur(&self) {
        self.send("game.blur()");
    }
    pub fn resize(&self, width: f64, height: f64, ratio: f64) {
        self.send(&format!("game.resize({width},{height},{ratio})"));
    }
    pub fn text(&self, selector: &str) -> String {
        let source = format!(
            "document.querySelector({})?.textContent??''",
            quoted(selector)
        );
        self.engine.eval_text(&source).unwrap_or_default()
    }

    /// Choose a service on the start screen and begin. Stations are given by
    /// number because names repeat on the Line 6 loop.
    pub fn depart(&mut self, code: &str, dir: i32, station: &str) -> Result<(), String> {
        let plan = format!(
            "game.depart({},{dir},{},'drive')",
            quoted(code),
            quoted(station)
        );
        if self.engine.eval_text(&plan)? != "true" {
            return Err(format!("{code} {station} 출발 선택을 할 수 없습니다."));
        }
        for _ in 0..4000 {
            self.tick(0.001, wall_clock())?;
            if self.status.stage.as_deref() == Some("on") {
                return Ok(());
            }
            if self.status.screen == "select" {
                break;
            }
        }
        Err(format!(
            "{code} {station} 운행을 시작하지 못했습니다.\n{}",
            self.engine.eval_text("game.errors.join('\\n')")?
        ))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn public() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../public")
    }
    /// The web code recurses deeper than a test thread's default stack.
    #[cfg(feature = "web-oracle")]
    pub(crate) fn large_stack(run: impl FnOnce() + Send + 'static) {
        std::thread::Builder::new()
            .stack_size(16 << 20)
            .spawn(run)
            .unwrap()
            .join()
            .unwrap();
    }
    #[cfg(feature = "web-oracle")]
    impl Page {
        pub(crate) fn play(&mut self, seconds: f64) {
            for _ in 0..(seconds * 60.).round() as usize {
                self.tick(1. / 60., 1_797_390_000_000.).unwrap();
            }
        }
        pub(crate) fn trip(&self) -> &Trip {
            self.status.trip.as_ref().unwrap()
        }
        /// Test access to the web simulation, to place a train at a stop.
        pub(crate) fn script(&mut self, source: &str) -> String {
            let out = self.engine.eval_text(source).unwrap();
            self.read().unwrap();
            out
        }
    }

    #[cfg(feature = "web-oracle")]
    #[test]
    fn drives_in_the_embedded_engine_and_keeps_settings() {
        large_stack(|| {
            let folder = std::env::temp_dir().join(format!("seoul-page-{}", std::process::id()));
            let file = folder.join("settings.json");
            let mut page = Page::new(Setup::new(&public(), Some(file.clone()))).unwrap();
            assert_eq!(page.status.screen, "select");
            page.depart("K3", 1, "335").unwrap();
            let start = page.trip().position;
            assert_eq!(
                (page.trip().phase.as_str(), page.trip().doors),
                ("open", 1.)
            );
            page.tap("Space");
            page.play(4.6);
            page.key("KeyW", true, false, Modifiers::default());
            page.play(1.);
            page.key("KeyW", false, false, Modifiers::default());
            page.play(10.);
            assert_eq!(page.trip().notch, 5);
            assert!(page.trip().speed > 5. && page.trip().position > start + 30.);
            assert!(page.text("#next-name").contains("압구정"));
            page.tap("KeyY");
            page.play(0.05);
            assert!(page.status.preferences.mouse_look);
            drop(page);
            let page = Page::new(Setup::new(&public(), Some(file))).unwrap();
            assert!(page.status.preferences.mouse_look);
            std::fs::remove_dir_all(folder).unwrap();
        });
    }
}
