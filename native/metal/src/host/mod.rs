//! Runs the web scene code (src/scene, src/train) in JavaScriptCore on its
//! own thread and hands scene packets to the renderer. The byte layout is
//! described in docs/metal-parity/scn-format.md.
#![allow(dead_code)]
mod canvas;
pub mod jsc;
pub mod pose;
pub mod swap;

use jsc::Engine;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::JoinHandle;
use std::time::Duration;

static BUNDLE: &str = include_str!(concat!(env!("OUT_DIR"), "/scene-host.js"));

/// The web start page, the game and the scene in one script. Drive it with
/// `game.tick(now, wall)` and collect changes with `host.take()`.
pub static APP: &str = include_str!(concat!(env!("OUT_DIR"), "/scene-app.js"));

/// Loaded scene, still bound to the thread it was created on.
pub struct Scene {
    engine: Engine,
    pub jit: bool,
}

impl Scene {
    pub fn load(public: &Path) -> Result<Self, String> {
        Self::load_with(public, |_| ())
    }

    /// `extend` can register further native functions, such as the canvas.
    pub fn load_with(public: &Path, extend: impl FnOnce(&Engine)) -> Result<Self, String> {
        let engine = Engine::new(public);
        extend(&engine);
        let jit = Engine::has_jit();
        if !jit {
            eprintln!(
                "경고: JavaScriptCore JIT가 꺼져 있어 장면 준비가 10배 이상 느립니다. \
                 com.apple.security.cs.allow-jit 권한으로 서명하세요."
            );
        }
        engine.run(BUNDLE, "scene-host.js")?;
        Ok(Self { engine, jit })
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Build the world for one pose (JSON, fields of scripts/parity/poses.json).
    pub fn open(&self, pose: &str, mut progress: impl FnMut(&str)) -> Result<(), String> {
        serde_json::from_str::<serde_json::Value>(pose).map_err(|e| format!("포즈 JSON: {e}"))?;
        self.engine.run(&format!("void host.open({pose})"), "host")?;
        let mut shown = String::new();
        loop {
            self.tick()?;
            let error = self.engine.eval_text("host.error??''")?;
            if !error.is_empty() {
                return Err(error);
            }
            if self.engine.eval_text("host.ready")? == "true" {
                return Ok(());
            }
            let message = self.engine.eval_text("host.message")?;
            if message != shown {
                progress(&message);
                shown = message;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Leave parts of the scene, such as `track`, to ported code (`swap`).
    /// Call before the first packet.
    pub fn replace(&self, parts: &str) -> Result<(), String> {
        let names: Vec<&str> = parts.split(',').collect();
        self.engine.run(&format!("host.replace({})", serde_json::json!(names)), "host")
    }

    /// Render until every queued station part and image has arrived.
    pub fn settle(&self) -> Result<(), String> {
        let mut quiet = 0;
        for i in 1..=400 {
            self.tick()?;
            // Monitors and boards skip updates by the clock.
            let render = format!("host.render(performance.now()+{})", i * 250);
            self.engine.run(&render, "host")?;
            quiet = if self.engine.eval_text("host.pending()")? == "true" { 0 } else { quiet + 1 };
            if quiet == 5 {
                break;
            }
        }
        Ok(())
    }

    fn tick(&self) -> Result<(), String> {
        self.engine.run("host.tick()", "host")
    }

    /// Advance the simulation and take the changes since the last packet.
    pub fn frame(&self, dt: f64) -> Result<Vec<u8>, String> {
        self.tick()?;
        self.engine.eval_bytes(&format!("host.frame({dt})"))
    }

    pub fn take(&self) -> Result<Vec<u8>, String> {
        self.engine.eval_bytes("host.take()")
    }

    /// Full packet for a receiver which starts over. Later packets build on it.
    pub fn resync(&self) -> Result<Vec<u8>, String> {
        self.engine.eval_bytes("host.resync()")
    }

    /// Mesh count, instance count and checksum as JSON.
    pub fn tally(&self) -> Result<String, String> {
        self.engine.eval_text("JSON.stringify(host.tally())")
    }
}

pub enum Command {
    Open(String),
    /// Seconds to advance, followed by one packet.
    Frame(f64),
    /// Evaluate input handling in the scene context.
    Script(String),
}

pub enum Event {
    Progress(String),
    Ready,
    Packet(Vec<u8>),
    Error(String),
}

/// Scene thread. The main thread keeps drawing the previous packet while
/// the next one is being built.
pub struct Host {
    commands: Option<Sender<Command>>,
    events: Receiver<Event>,
    thread: Option<JoinHandle<()>>,
}

impl Host {
    pub fn spawn(public: PathBuf) -> Self {
        let (commands, inbox) = channel::<Command>();
        let (outbox, events) = channel();
        let thread = std::thread::Builder::new()
            .name("scene".into())
            .stack_size(16 << 20)
            .spawn(move || {
                let fail = |e| drop(outbox.send(Event::Error(e)));
                let scene = match Scene::load(&public) {
                    Ok(scene) => scene,
                    Err(e) => return fail(e),
                };
                while let Ok(command) = inbox.recv() {
                    let result = match command {
                        Command::Open(pose) => scene
                            .open(&pose, |m| drop(outbox.send(Event::Progress(m.into()))))
                            .map(|()| Event::Ready),
                        Command::Frame(dt) => scene.frame(dt).map(Event::Packet),
                        Command::Script(source) => match scene.engine.run(&source, "input") {
                            Ok(()) => continue,
                            Err(e) => Err(e),
                        },
                    };
                    if outbox.send(result.unwrap_or_else(Event::Error)).is_err() {
                        return;
                    }
                }
            })
            .expect("장면 스레드");
        Self { commands: Some(commands), events, thread: Some(thread) }
    }

    pub fn send(&self, command: Command) -> bool {
        self.commands.as_ref().is_some_and(|c| c.send(command).is_ok())
    }

    /// Next finished event, without waiting. None also when the thread ended.
    pub fn poll(&self) -> Option<Event> {
        match self.events.try_recv() {
            Ok(event) => Some(event),
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => None,
        }
    }

    pub fn wait(&self) -> Option<Event> {
        self.events.recv().ok()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.commands = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Pixel size from the header of a PNG, JPEG, WebP or Radiance file.
pub fn image_size(b: &[u8]) -> Option<(u32, u32)> {
    let be16 = |i: usize| Some(u16::from_be_bytes(b.get(i..i + 2)?.try_into().ok()?) as u32);
    let be32 = |i: usize| Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?));
    let le = |i: usize, n: usize| {
        Some(b.get(i..i + n)?.iter().rev().fold(0u32, |v, &x| v << 8 | x as u32))
    };
    if b.starts_with(b"\x89PNG") {
        return Some((be32(16)?, be32(20)?));
    }
    if b.starts_with(&[0xff, 0xd8]) {
        let mut i = 2;
        loop {
            let kind = *b.get(i + 1)?;
            if matches!(kind, 0xc0..=0xcf) && !matches!(kind, 0xc4 | 0xc8 | 0xcc) {
                return Some((be16(i + 7)?, be16(i + 5)?));
            }
            i += 2 + be16(i + 2)? as usize;
        }
    }
    if b.get(8..12) == Some(b"WEBP") {
        return match b.get(12..16)? {
            b"VP8X" => Some((1 + le(24, 3)?, 1 + le(27, 3)?)),
            b"VP8 " => Some((le(26, 2)? & 0x3fff, le(28, 2)? & 0x3fff)),
            b"VP8L" => le(21, 4).map(|n| (1 + (n & 0x3fff), 1 + (n >> 14 & 0x3fff))),
            _ => None,
        };
    }
    let head = String::from_utf8_lossy(b.get(..b.len().min(512))?).into_owned();
    let line = head.lines().find_map(|l| l.strip_prefix("-Y "))?;
    let (h, w) = line.split_once(" +X ")?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn public() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../public")
    }

    #[test]
    fn reads_image_sizes() {
        for (name, size) in [
            ("art/posters.png", None),
            ("materials/concrete_floor_03_Diffuse.jpg", None),
            ("materials/kloofendal_38d_partly_cloudy_puresky.hdr", None),
            ("art/seoul/3.webp", None::<(u32, u32)>),
        ] {
            let found = image_size(&std::fs::read(public().join(name)).unwrap());
            let (w, h) = found.unwrap_or_else(|| panic!("{name}"));
            assert!((16..=8192).contains(&w) && (16..=8192).contains(&h), "{name} {w}x{h}");
            assert!(size.is_none() || size == found);
        }
        assert_eq!(image_size(b"not an image"), None);
    }

    #[test]
    fn exceptions_carry_the_message_and_stack() {
        let engine = Engine::new(&public());
        let e = engine.run("function deep(){throw Error('고장')}\ndeep()", "test.js").unwrap_err();
        assert!(e.contains("고장") && e.contains("deep"), "{e}");
        assert_eq!(engine.eval_number("1+2").unwrap(), 3.);
    }

    #[test]
    fn files_outside_public_are_refused() {
        let engine = Engine::new(&public());
        for name in ["../package.json", "/etc/hosts", "data/../../package.json", ""] {
            let source = format!("native.read({name:?})===null");
            assert_eq!(engine.eval_text(&source).unwrap(), "true", "{name}");
        }
        assert_eq!(engine.eval_text("native.read('robots.txt').byteLength>0").unwrap(), "true");
    }

    #[test]
    fn a_released_scene_is_collected_on_a_worker_thread() {
        // The engine puts off collecting a small heap whatever it is asked,
        // so this has to be some twenty megabytes.
        let left = |ask: &'static str| {
            let work = move || {
                let engine = Engine::new(&public());
                let make = "globalThis.seen=[];(()=>{for(let i=0;i<20000;i++)\
                            seen.push(new WeakRef({data:new Array(100).fill(i)}))})()";
                engine.run(make, "make").unwrap();
                engine.run(ask, "ask").unwrap();
                engine.eval_number("seen.filter(r=>r.deref()).length").unwrap()
            };
            std::thread::spawn(work).join().unwrap()
        };
        assert!(left("0") > 10000.);
        // The stack is scanned conservatively, so a few may stay.
        assert!(left("native.garbage()") < 200.);
    }

    #[test]
    fn buffers_and_text_cross_the_boundary() {
        let engine = Engine::new(&public());
        assert_eq!(engine.eval_bytes("native.utf8('역 A😀')").unwrap(), "역 A😀".as_bytes());
        assert_eq!(engine.eval_text("native.text(native.utf8('역 A😀'))").unwrap(), "역 A😀");
        assert_eq!(engine.eval_bytes("new Uint8Array([1,2,3]).buffer").unwrap(), [1, 2, 3]);
        assert!(engine.eval_bytes("undefined").unwrap().is_empty());
    }
}
