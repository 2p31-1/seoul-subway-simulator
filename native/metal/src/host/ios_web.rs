//! Scene source for iOS. Apps there cannot enable JIT for their own
//! JavaScriptCore, so the web scene code runs in a hidden WKWebView
//! (`native/ios/SeoulMetal/SceneWebHost.swift`). This module has the same
//! [`Host`] interface as the macOS scene thread: commands go out through a C
//! callback, packets come back through `seoul_metal_scene_event`.
#![allow(dead_code)]
use std::collections::VecDeque;
use std::ffi::{CString, c_char, c_void};
use std::path::PathBuf;
use std::sync::Mutex;

pub enum Command {
    /// Pose as JSON, fields of scripts/parity/poses.json.
    Open(String),
    /// Seconds to advance, followed by one packet.
    Frame(f64),
    /// Run the web game from its start screen. The text is the part of the
    /// web address after "?".
    Start(String),
    /// Seconds of the game clock and the time of day in ms since 1970. The
    /// answer is a `State` followed by a packet, empty without a scene.
    Tick(f64, f64),
    /// Evaluate input handling in the scene context.
    Script(String),
}

pub enum Event {
    Progress(String),
    Ready,
    Packet(Vec<u8>),
    /// `{"state":game.state(),"sounds":game.drain()}`.
    State(String),
    Error(String),
    /// WebKit ended its process, usually for memory. The scene is gone and
    /// has to be opened again at the current position.
    Lost,
}

type Handler = extern "C" fn(*mut c_void, *const c_char);

struct Bridge {
    handler: Option<(Handler, usize)>,
    /// Commands sent before the app installed its handler.
    early: Vec<CString>,
    events: VecDeque<Event>,
    /// Frames without an answer.
    running: u32,
    /// Number of the latest `Open`.
    scene: u32,
}

static BRIDGE: Mutex<Bridge> =
    Mutex::new(Bridge { handler: None, early: Vec::new(), events: VecDeque::new(), running: 0, scene: 0 });

fn bridge() -> std::sync::MutexGuard<'static, Bridge> {
    BRIDGE.lock().unwrap_or_else(|e| e.into_inner())
}

fn script(command: &Command, scene: u32) -> String {
    match command {
        Command::Open(pose) => format!("seoul.open({pose},{scene})"),
        Command::Frame(dt) => format!("seoul.frame({dt})"),
        Command::Start(query) => format!("seoul.start({},{scene})", serde_json::json!(query)),
        Command::Tick(dt, wall) => format!("seoul.tick({dt},{wall})"),
        Command::Script(source) => format!("seoul.script({})", serde_json::json!(source)),
    }
}

/// There is one web view per process, so every `Host` shares the bridge.
pub struct Host(());

impl Host {
    /// The web view reads the files itself; the path is for the other hosts.
    pub fn spawn(_public: PathBuf) -> Self {
        let mut b = bridge();
        b.events.clear();
        b.running = 0;
        Self(())
    }

    /// False when a frame was not sent because two are still being built.
    /// The next call should then carry the time of both.
    pub fn send(&self, command: Command) -> bool {
        let mut b = bridge();
        match command {
            Command::Frame(dt) | Command::Tick(dt, _) if !dt.is_finite() || b.running >= 2 => return false,
            Command::Frame(_) | Command::Tick(..) => b.running += 1,
            Command::Open(_) | Command::Start(_) => {
                // Answers for the previous scene must not reach the new one.
                b.scene = b.scene.wrapping_add(1).max(1);
                b.events.clear();
                b.running = 0;
            }
            Command::Script(_) => {}
        }
        let Ok(text) = CString::new(script(&command, b.scene)) else { return false };
        match b.handler {
            Some((call, context)) => {
                drop(b);
                call(context as *mut c_void, text.as_ptr());
            }
            None => b.early.push(text),
        }
        true
    }

    /// Next finished event, without waiting.
    pub fn poll(&self) -> Option<Event> {
        bridge().events.pop_front()
    }
}

/// `handler` receives JavaScript for the scene page, on the thread which
/// runs the engine. NULL removes it.
#[unsafe(no_mangle)]
pub extern "C" fn seoul_metal_scene_set_handler(handler: Option<Handler>, context: *mut c_void) {
    let mut b = bridge();
    b.handler = handler.map(|h| (h, context as usize));
    let Some(call) = handler else { return };
    let early = std::mem::take(&mut b.early);
    drop(b);
    for text in early {
        call(context, text.as_ptr());
    }
}

/// Answer of the scene page for the scene of that number, 0 for the page
/// itself. kind: 0 progress, 1 ready, 2 packet, 3 error,
/// 4 process lost, 5 state. The bytes are copied.
///
/// # Safety
/// `bytes` must point to `len` readable bytes, or be NULL with `len` 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_scene_event(
    scene: u32,
    kind: u32, bytes: *const u8, len: usize) {
    let mut b = bridge();
    if scene != 0 && scene != b.scene {
        return;
    }
    let data = if bytes.is_null() || len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(bytes, len) }.to_vec()
    };
    let text = |data: Vec<u8>| String::from_utf8_lossy(&data).into_owned();
    let event = match kind {
        0 => Event::Progress(text(data)),
        1 => Event::Ready,
        2 => {
            b.running = b.running.saturating_sub(1);
            Event::Packet(data)
        }
        3 => {
            b.running = 0;
            Event::Error(text(data))
        }
        4 => {
            b.running = 0;
            b.events.clear();
            Event::Lost
        }
        5 => Event::State(text(data)),
        _ => return,
    };
    b.events.push_back(event);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    static SENT: Mutex<Vec<String>> = Mutex::new(Vec::new());
    extern "C" fn record(_: *mut c_void, text: *const c_char) {
        let text = unsafe { CStr::from_ptr(text) }.to_str().unwrap().to_owned();
        SENT.lock().unwrap().push(text);
    }

    // One test: the bridge is shared by the whole process.
    #[test]
    fn commands_and_answers_cross_the_bridge() {
        let host = Host::spawn(PathBuf::new());
        assert!(host.send(Command::Open(r#"{"route":"K3"}"#.into())));
        seoul_metal_scene_set_handler(Some(record), std::ptr::null_mut());
        assert_eq!(*SENT.lock().unwrap(), [r#"seoul.open({"route":"K3"},1)"#]);
        let answer = |scene, kind, data: &[u8]| unsafe {
            seoul_metal_scene_event(scene, kind, data.as_ptr(), data.len())
        };
        let event = |kind, data: &[u8]| answer(if kind == 4 { 0 } else { 1 }, kind, data);
        event(0, "조명".as_bytes());
        event(1, b"");
        assert!(matches!(host.poll(), Some(Event::Progress(s)) if s == "조명"));
        assert!(matches!(host.poll(), Some(Event::Ready)));
        // Two frames in flight at most; an answer frees one.
        assert!(host.send(Command::Frame(0.5)) && host.send(Command::Frame(0.25)));
        assert!(!host.send(Command::Frame(0.25)));
        event(2, b"SCN1");
        assert!(host.send(Command::Frame(0.25)));
        assert!(matches!(host.poll(), Some(Event::Packet(p)) if p == b"SCN1"));
        event(2, b"");
        assert!(matches!(host.poll(), Some(Event::Packet(p)) if p.is_empty()));
        assert!(host.send(Command::Tick(0.5, 1e12)));
        event(5, b"{}");
        assert!(matches!(host.poll(), Some(Event::State(s)) if s == "{}"));
        assert_eq!(SENT.lock().unwrap().last().unwrap(), "seoul.tick(0.5,1000000000000)");
        // A lost process drops what was queued and the frames in flight.
        event(2, b"SCN1");
        event(4, b"");
        assert!(matches!(host.poll(), Some(Event::Lost)));
        assert!(host.poll().is_none() && host.send(Command::Frame(0.)));
        // A new scene drops late answers for the old one.
        assert!(host.send(Command::Open("{}".into())));
        answer(1, 2, b"SCN1");
        assert!(host.poll().is_none());
        answer(2, 1, b"");
        assert!(matches!(host.poll(), Some(Event::Ready)));
        answer(2, 99, b"");
        assert!(host.poll().is_none() && !host.send(Command::Frame(f64::NAN)));
        seoul_metal_scene_set_handler(None, std::ptr::null_mut());
    }
}
