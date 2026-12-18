//! On-board PA. All text comes from the web game's announcement-scripts.ts.
//! On macOS a single background worker owns and reaps /usr/bin/say,
//! including when the train stops and the render loop sleeps between input
//! events. iOS cannot launch processes and speaks through AVSpeechSynthesizer.
use crate::{Drive, Route, sim::STOP_TOLERANCE};
use std::{collections::HashMap, sync::OnceLock};
#[cfg(target_os = "macos")]
use std::{
    collections::VecDeque,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread::{self, JoinHandle},
    time::Duration,
};

mod speech;

#[cfg(target_os = "macos")]
const SAY: &str = "/usr/bin/say";
type Pair = [&'static str; 2];
#[derive(Clone, Copy)]
struct Lines {
    close: Pair,
    first: Pair,
    depart: Pair,
    approach: Pair,
    brief: Pair,
}
type Scripts = HashMap<(&'static str, i32, usize), Lines>;

fn scripts() -> &'static Scripts {
    static TABLE: OnceLock<Scripts> = OnceLock::new();
    TABLE.get_or_init(|| {
        include_str!(concat!(env!("OUT_DIR"), "/announcement.tsv"))
            .lines()
            .map(|row| {
                let mut fields = row.split('\t');
                let key = (
                    fields.next().unwrap(),
                    fields.next().unwrap().parse().unwrap(),
                    fields.next().unwrap().parse().unwrap(),
                );
                let mut pair = || [fields.next().unwrap(), fields.next().unwrap()];
                let text = Lines {
                    close: pair(),
                    first: pair(),
                    depart: pair(),
                    approach: pair(),
                    brief: pair(),
                };
                (key, text)
            })
            .collect()
    })
}

#[cfg(target_os = "macos")]
#[derive(Default)]
struct Voices([Option<String>; 2]);
#[cfg(target_os = "macos")]
impl Voices {
    fn parse(list: &str) -> Self {
        // Localized say names can contain spaces and a parenthesized language.
        // Preserve the complete name exactly as listed. Never fall back to
        // the system default, which may speak an entirely different language.
        let entries: Vec<_> = list
            .lines()
            .filter_map(|row| {
                let info = row.split_once('#')?.0.trim();
                let (name, locale) = info.rsplit_once(char::is_whitespace)?;
                Some((name.trim(), locale))
            })
            .collect();
        let best = |language: &str, preferred: &[&str]| {
            entries
                .iter()
                .filter(|(name, locale)| {
                    locale.starts_with(language)
                        && !name.is_empty()
                        && !entries
                            .iter()
                            .any(|(n, l)| n == name && !l.starts_with(language))
                })
                .min_by_key(|(name, locale)| {
                    let rank = preferred.iter().position(|p| {
                        name.split_whitespace()
                            .next()
                            .unwrap_or("")
                            .eq_ignore_ascii_case(p)
                    });
                    (rank.unwrap_or(preferred.len()), *locale != "en_US")
                })
                .map(|(name, _)| (*name).to_owned())
        };
        Self([best("ko_", speech::KOREAN), best("en_", speech::ENGLISH)])
    }
    fn installed() -> &'static Self {
        static VOICES: OnceLock<Voices> = OnceLock::new();
        VOICES.get_or_init(|| {
            Command::new(SAY)
                .args(["-v", "?"])
                .output()
                .ok()
                .filter(|out| out.status.success())
                .map(|out| Self::parse(&String::from_utf8_lossy(&out.stdout)))
                .unwrap_or_default()
        })
    }
    fn commands(&self, lines: Pair, volume: f32) -> impl Iterator<Item = Command> + '_ {
        self.0
            .iter()
            .zip(lines)
            .enumerate()
            .filter_map(move |(i, (name, text))| {
                if text.is_empty() {
                    return None;
                }
                let voice = name.as_ref()?;
                let mut cmd = Command::new(SAY);
                cmd.args(["-v", voice, "-r", if i == 0 { "185" } else { "172" }]);
                // say has no volume flag; an embedded command scales the text.
                if volume < 1. {
                    cmd.arg(format!("[[volm {volume:.2}]] {text}"));
                } else {
                    cmd.arg(text);
                }
                cmd.stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                Some(cmd)
            })
    }
}

enum Message {
    Cancel,
    Speak(Pair, bool), // Replace stale guidance, or follow a door warning.
    Volume(f32),       // For guidance queued afterwards.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Exit,
}
#[cfg(target_os = "macos")]
struct Worker {
    tx: Sender<Message>,
    handle: Option<JoinHandle<()>>,
}
#[cfg(target_os = "macos")]
impl Worker {
    fn send(&self, message: Message) {
        let _ = self.tx.send(message);
    }
    fn new() -> Option<Self> {
        let (tx, rx) = mpsc::channel();
        let handle = thread::Builder::new()
            .name("station-pa".into())
            .spawn(move || play(rx))
            .ok()?;
        Some(Self {
            tx,
            handle: Some(handle),
        })
    }
}
#[cfg(target_os = "macos")]
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.tx.send(Message::Exit);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}
#[cfg(target_os = "macos")]
fn stop(child: &mut Option<Child>) {
    if let Some(mut p) = child.take() {
        let _ = p.kill();
        let _ = p.wait();
    }
}
#[cfg(target_os = "macos")]
fn play(rx: Receiver<Message>) {
    let voices = Voices::installed();
    let mut child: Option<Child> = None;
    let mut queue = VecDeque::new();
    let mut volume = 1.;
    loop {
        let message = if child.is_some() {
            match rx.recv_timeout(Duration::from_millis(40)) {
                Ok(event) => Some(event),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => Some(Message::Exit),
            }
        } else {
            Some(rx.recv().unwrap_or(Message::Exit))
        };
        // Drain before spawning, so a cancellation received during discovery
        // prevents even a fraction of the previous service from being heard.
        for event in message.into_iter().chain(rx.try_iter()) {
            if !matches!(event, Message::Speak(_, false) | Message::Volume(_)) {
                queue.clear();
                stop(&mut child);
            }
            match event {
                Message::Cancel => (),
                Message::Exit => return,
                Message::Volume(v) => volume = v,
                Message::Speak(lines, _) => queue.extend(voices.commands(lines, volume)),
            }
        }
        if let Some(p) = &mut child {
            match p.try_wait() {
                Ok(None) => continue,
                Ok(Some(_)) => child = None,
                Err(_) => stop(&mut child),
            }
        }
        while let Some(mut command) = queue.pop_front() {
            if let Ok(next) = command.spawn() {
                child = Some(next);
                break;
            }
        }
    }
}

// The synthesizer keeps its own queue and plays off the main thread, so
// the iOS worker applies each message directly on the app thread.
#[cfg(target_os = "ios")]
struct Worker(speech::Speaker);
#[cfg(target_os = "ios")]
impl Worker {
    fn new() -> Option<Self> {
        speech::Speaker::new().map(Self)
    }
    fn send(&self, message: Message) {
        match message {
            Message::Cancel | Message::Exit => self.0.stop(),
            Message::Volume(v) => self.0.set_volume(v),
            Message::Speak(lines, replace) => {
                if replace {
                    self.0.stop();
                }
                self.0.speak(lines);
            }
        }
    }
}

// No speech backend elsewhere: cues are computed and dropped.
#[cfg(not(any(target_os = "macos", target_os = "ios")))]
struct Worker;
#[cfg(not(any(target_os = "macos", target_os = "ios")))]
impl Worker {
    fn new() -> Option<Self> {
        None
    }
    fn send(&self, _: Message) {}
}

#[derive(Default)]
struct Journey {
    route: String,
    dir: i32,
    previous: f64,
    opened: bool,
    ready: Option<usize>,
    has_departed: bool,
    announced: Option<usize>,
}
impl Journey {
    fn reset_needed(&self, d: &Drive, r: &Route) -> bool {
        self.route != r.code || self.dir != r.dir || (self.previous - d.position).abs() > 15.
    }

    fn cue(&mut self, d: &Drive, r: &Route) -> Option<Message> {
        let closed = self.opened && !d.doors;
        self.previous = d.position;
        self.opened = d.doors;
        let p = d.position as f32;
        let lines = |i: usize| scripts().get(&(r.code.as_str(), r.dir, i));
        if d.speed == 0. {
            if let Some(idx) = r
                .stops
                .iter()
                .position(|s| s.serve && (f64::from(s.d) - d.position).abs() <= STOP_TOLERANCE)
            {
                self.ready = (idx + 1 < r.stops.len()).then_some(idx);
                if closed {
                    return Some(Message::Speak(lines(idx)?.close, true));
                }
            }
            return None;
        }
        if d.reverser <= 0 || d.doors {
            return None;
        }
        if d.speed >= 0.85
            && let Some(i) = self.ready.take()
        {
            let stop = lines(i)?;
            let pair = if self.has_departed {
                stop.depart
            } else {
                stop.first
            };
            self.has_departed = true;
            if p - r.stops[i].d < 55. && !pair[0].is_empty() {
                return Some(Message::Speak(pair, false));
            }
        }
        let (index, target) = r
            .stops
            .iter()
            .enumerate()
            .find(|(_, s)| s.serve && f64::from(s.d) > d.position + STOP_TOLERANCE)?;
        if self.announced == Some(index) {
            return None;
        }
        let gap = target.d - p;
        let from = r.stops[..index].iter().rfind(|s| s.serve)?;
        // Start earlier for longer interchange or terminal guidance. Limit
        // the lead on closely spaced stops so departure can finish first.
        let text = lines(index)?;
        let duration = 3.
            + text.approach[0].chars().count() as f32 / 5.2
            + text.approach[1].split_whitespace().count() as f32 / 2.6;
        let lead = (d.speed as f32 * (duration + 7.))
            .clamp(240., 1050.)
            .min((target.d - from.d) * 0.74);
        if gap > lead {
            return None;
        }
        self.announced = Some(index);
        let brief = gap / (d.speed as f32) < duration - 3.;
        Some(Message::Speak(
            if brief { text.brief } else { text.approach },
            true,
        ))
    }
}

pub struct Announcement {
    trip: Journey,
    worker: Option<Worker>,
    volume: f32,
}

impl Announcement {
    pub fn new() -> Self {
        Self {
            trip: Journey::default(),
            worker: None,
            volume: 1.,
        }
    }

    /// PA level, 0 to 1. Zero silences it like mute.
    #[allow(dead_code)] // Called by the iOS engine ABI.
    pub fn set_volume(&mut self, volume: f32) {
        let volume = if volume.is_finite() {
            volume.clamp(0., 1.)
        } else {
            1.
        };
        if volume == self.volume {
            return;
        }
        self.volume = volume;
        if let Some(w) = &self.worker {
            w.send(Message::Volume(volume));
        }
    }
    /// Silence the PA at once, e.g. when the app leaves the foreground, so
    /// queued guidance is not heard late. The next update starts afresh.
    #[allow(dead_code)] // Called by the iOS lifecycle bridge.
    pub fn suspend(&mut self) {
        if let Some(w) = &self.worker {
            w.send(Message::Cancel);
        }
        self.trip = Journey::default();
    }

    pub fn update(&mut self, drive: &Drive, route: &Route) {
        let inactive = self.volume == 0.
            || drive.muted
            || drive.paused
            || drive.menu
            || drive.help
            || drive.reverser < 0;
        if inactive || self.trip.reset_needed(drive, route) {
            if !self.trip.route.is_empty()
                && let Some(w) = &self.worker
            {
                w.send(Message::Cancel);
            }
            self.trip = Journey::default();
            if inactive {
                return;
            }
            self.trip.route = route.code.clone();
            self.trip.dir = route.dir;
        }
        if let Some(cue) = self.trip.cue(drive, route) {
            if self.worker.is_none() && !crate::audio::silenced() {
                self.worker = Worker::new();
                if let Some(w) = &self.worker
                    && self.volume < 1.
                {
                    w.send(Message::Volume(self.volume));
                }
            }
            if let Some(w) = &self.worker {
                w.send(cue);
            }
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn bilingual_voice_selection_is_explicit() {
        let voices = Voices::parse(
            "Daniel  en_GB # Hello\nEddy (한국어(한국)) ko_KR # 안녕\nSamantha (영어(미국))  en_US # Hello\nYuna (한국어(한국)) ko_KR # 안녕",
        );
        // Inspect argv only. The unit tests never play any sound.
        let commands: Vec<_> = voices
            .commands(["이번 역은 옥수입니다.", "This stop is Oksu."], 1.)
            .collect();
        assert_eq!(commands.len(), 2);
        assert_eq!(
            commands[0].get_args().nth(1).unwrap(),
            "Yuna (한국어(한국))"
        );
        assert_eq!(
            commands[1].get_args().nth(1).unwrap(),
            "Samantha (영어(미국))"
        );
        assert_eq!(commands[1].get_args().last().unwrap(), "This stop is Oksu.");
        let quiet: Vec<_> = voices.commands(["옥수", "Oksu"], 0.4).collect();
        assert_eq!(quiet[1].get_args().last().unwrap(), "[[volm 0.40]] Oksu");
        let ko_only = Voices::parse("Yuna ko_KR # 안녕");
        assert_eq!(ko_only.commands(["", "This stop is Oksu."], 1.).count(), 0);
        let ambiguous = Voices::parse("Shared ko_KR # 안녕\nShared en_US # Hello");
        assert_eq!(ambiguous.commands(["옥수", "Oksu"], 1.).count(), 0);
    }

    #[test]
    fn pa_and_doors_use_the_same_station_tolerance() {
        let routes = Route::catalog();
        let r = routes
            .iter()
            .find(|r| r.code == "K1" && r.dir == 1)
            .unwrap();
        for delta in [-1.251, -1.25, -1.1, 1.1, 1.25, 1.251] {
            let mut trip = Journey::default();
            let mut d = Drive::new(&r.stops[r.default_stop]);
            d.position += delta;
            assert!(trip.cue(&d, r).is_none());
            assert_eq!(trip.ready.is_some(), d.nearby(r).is_some());
            assert_eq!(trip.ready.is_some(), delta.abs() <= 1.25);
        }
    }

    #[test]
    fn route_text_and_cues_without_audio() {
        let routes = Route::catalog();
        let mut served = 0;
        for r in &routes {
            for (i, s) in r.stops.iter().enumerate() {
                let text = scripts().get(&(r.code.as_str(), r.dir, i));
                assert_eq!(text.is_some(), s.serve);
                if let Some(lines) = text {
                    served += 1;
                    assert!(lines.approach.iter().all(|part| !part.is_empty()));
                    assert!(lines.brief.iter().all(|part| !part.is_empty()));
                }
            }
        }
        assert_eq!(served, scripts().len());
        let route = routes
            .iter()
            .find(|r| r.code == "K9X" && r.dir == 1)
            .unwrap();
        let reverse = routes
            .iter()
            .find(|r| r.code == "K9X" && r.dir == -1)
            .unwrap();
        let mut d = Drive::new(&route.stops[0]);
        let (tx, rx) = mpsc::channel();
        let mut pa = Announcement {
            trip: Journey::default(),
            worker: Some(Worker { tx, handle: None }),
            volume: 1.,
        };
        d.doors = true;
        pa.update(&d, route);
        d.doors = false;
        pa.update(&d, route);
        assert!(matches!(rx.try_recv(),Ok(Message::Speak([ko,_],true)) if ko.contains("닫")));
        d.speed = 2.;
        d.position += 2.;
        pa.update(&d, route);
        assert!(
            matches!(rx.try_recv(),Ok(Message::Speak([ko,en],false)) if ko.contains("급행")&&en.contains("express"))
        );
        let next = route.stops.iter().skip(1).find(|s| s.serve).unwrap();
        assert_eq!(next.name, "마곡나루");
        d.speed = 16.;
        while d.position + 15. < next.d as f64 {
            d.position += 10.;
            pa.update(&d, route);
        }
        assert!(
            matches!(rx.try_recv(),Ok(Message::Speak([ko,en],true)) if ko.contains("마곡나루")&&en.contains("Magongnaru"))
        );
        assert!(rx.try_recv().is_err());
        d = Drive::new(&reverse.stops[0]);
        pa.update(&d, reverse);
        assert!(matches!(rx.try_recv(), Ok(Message::Cancel)));
        d.muted = true;
        pa.update(&d, reverse);
        assert!(matches!(rx.try_recv(), Ok(Message::Cancel)));
        d.muted = false;
        pa.set_volume(0.);
        assert!(matches!(rx.try_recv(), Ok(Message::Volume(0.))));
        pa.update(&d, reverse);
        assert!(rx.try_recv().is_err());
        drop(pa);
        assert!(matches!(rx.try_recv(), Ok(Message::Exit)));
    }
}
