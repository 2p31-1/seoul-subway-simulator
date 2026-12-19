//! On-board PA. All text comes from the web game's announcement-scripts.ts
//! and is read by AVSpeechSynthesizer. Announcement follows the native
//! simulation. Speech obeys the messages of the web game's own StationPA.
use crate::{
    Drive, Route,
    audio::{self, Event, Journey},
};
use seoul_port::seoul::announcement::{Language, Line, Progress, Voice};
use std::{
    collections::HashMap,
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

mod speech;
use speech::Speaker;

type Pair = [&'static str; 2];
#[derive(Clone, Copy)]
struct Lines {
    close: Pair,
    first: Pair,
    depart: Pair,
    approach: Pair,
    /// Transfer music before the approach cue, true for the Korail tune.
    music: Option<bool>,
    interchange: bool,
}
type Scripts = HashMap<&'static str, HashMap<(i32, usize), Lines>>;

fn scripts() -> &'static Scripts {
    static TABLE: OnceLock<Scripts> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Scripts::new();
        for row in include_str!(concat!(env!("OUT_DIR"), "/announcement.tsv")).lines() {
            let mut fields = row.split('\t');
            let mut next = || fields.next().unwrap();
            let route = table.entry(next()).or_default();
            let key = (next().parse().unwrap(), next().parse().unwrap());
            let mut pair = || [next(), next()];
            let text = Lines {
                close: pair(),
                first: pair(),
                depart: pair(),
                approach: pair(),
                music: match next() {
                    "" => None,
                    tune => Some(tune == "korail"),
                },
                interchange: next() == "1",
            };
            route.insert(key, text);
        }
        table
    })
}

fn lines(r: &Route, stop: usize) -> Option<&'static Lines> {
    scripts().get(r.code.as_str())?.get(&(r.dir, stop))
}

/// Whether the simulation announces this stop early enough for the transfer
/// music and both languages.
pub(crate) fn interchange(r: &Route, stop: usize) -> bool {
    lines(r, stop).is_some_and(|l| l.interchange)
}

/// Fleet code and number of the vehicle the web game runs on this service.
pub(crate) fn train(r: &Route) -> (&'static str, &'static str) {
    include_str!(concat!(env!("OUT_DIR"), "/trains.tsv"))
        .lines()
        .find_map(|row| row.strip_prefix(r.code.as_str())?.strip_prefix('\t'))
        .and_then(|train| train.split_once('\t'))
        .unwrap_or(("K1", "312025"))
}

/// Seconds of music before the Korean text, and between the two languages.
const LEAD: f64 = 3.4;
const GAP: f64 = 0.18;

#[derive(Debug, PartialEq)]
struct Cue {
    text: Pair,
    music: Option<bool>,
    closing: bool,
    /// Replace what is playing rather than follow it.
    replace: bool,
}

fn cue(event: Event, stop: usize, r: &Route, departed: bool) -> Option<Cue> {
    let lines = lines(r, stop)?;
    let text = match event {
        Event::Close => lines.close,
        Event::Depart if departed => lines.depart,
        Event::Depart => lines.first,
        Event::Approach => lines.approach,
        _ => return None,
    };
    (!text[0].is_empty()).then_some(Cue {
        text,
        music: lines.music.filter(|_| event == Event::Approach),
        closing: event == Event::Close,
        // The native train may leave 0.8 s after the doors close, when the
        // web one is still locked. Let the closing cue finish.
        replace: event != Event::Depart,
    })
}

pub struct Announcement {
    trip: Journey,
    active: bool,
    departed: bool,
    speaker: Option<Speaker>,
    volume: f32,
}

impl Announcement {
    pub fn new() -> Self {
        Self {
            trip: Journey::default(),
            active: false,
            departed: false,
            speaker: None,
            volume: audio::VOLUME,
        }
    }

    /// PA level, 0 to 1. Zero silences it like mute.
    #[allow(dead_code)] // Called by the iOS engine ABI.
    pub fn set_volume(&mut self, volume: f32) {
        let volume = if volume.is_finite() {
            volume.clamp(0., 1.)
        } else {
            audio::VOLUME
        };
        // Music follows at once, speech from its next line.
        if volume != self.volume && self.active {
            audio::set_transfer_volume(volume);
        }
        self.volume = volume;
    }

    /// Silence the PA at once, e.g. when the app leaves the foreground, so
    /// queued guidance is not heard late. The next update starts afresh.
    #[allow(dead_code)] // Called by the iOS lifecycle bridge.
    pub fn suspend(&mut self) {
        if self.active {
            self.silence();
        }
        self.trip = Journey::default();
        self.active = false;
        self.departed = false;
    }

    fn silence(&self) {
        audio::stop_transfer();
        if let Some(speaker) = &self.speaker {
            speaker.stop();
        }
    }

    fn cues(&mut self, drive: &Drive, route: &Route) -> Vec<Cue> {
        let events = self.trip.step(drive, route);
        let mut cues = Vec::new();
        for (event, stop) in events {
            cues.extend(cue(event, stop, route, self.departed));
            self.departed |= event == Event::Depart;
        }
        cues
    }

    pub fn update(&mut self, drive: &Drive, route: &Route) {
        let inactive = self.volume == 0.
            || drive.muted
            || drive.paused
            || drive.menu
            || drive.help
            || drive.reverser < 0;
        if inactive || self.trip.moved(drive, route) {
            self.suspend();
            if inactive {
                return;
            }
            self.active = true;
        }
        for cue in self.cues(drive, route) {
            if audio::silenced() {
                continue;
            }
            if self.speaker.is_none() {
                self.speaker = Speaker::new();
            }
            if cue.replace {
                self.silence();
            }
            if let Some(korail) = cue.music {
                audio::play_transfer(korail, self.volume);
            }
            let Some(speaker) = &self.speaker else {
                continue;
            };
            let mut delay = if cue.music.is_some() { LEAD } else { 0. };
            for (text, language) in cue
                .text
                .into_iter()
                .zip([Language::Korean, Language::English])
            {
                if !text.is_empty() && speaker.has(language) {
                    let pace = match (cue.closing, language) {
                        (true, _) => 1.22,
                        (_, Language::Korean) => 1.,
                        _ => 1.03,
                    };
                    speaker.speak(text, language, pace, speech::level(self.volume), delay);
                    delay = GAP;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Rendering,
    Queued,
    Playing,
}

/// The speech service behind the web game's StationPA: one line at a time,
/// rendered to memory for the mixer (audio/web.rs).
#[allow(dead_code)] // The web game runs on macOS only so far.
#[derive(Default)]
pub struct Speech {
    speaker: Option<Speaker>,
    line: Option<Spoken>,
    failed: Vec<u64>,
    /// Tests run off the main thread: a tone of so many seconds per line.
    #[cfg(test)]
    canned: Option<f64>,
}

struct Spoken {
    /// What the PA calls it. Every ride begins to count anew.
    id: u64,
    /// What the synthesizer and the mixer call it.
    serial: u64,
    stage: Stage,
}

#[allow(dead_code)]
impl Speech {
    /// The synthesizer needs the run loop of the main thread. Any thread may
    /// own the service.
    pub fn new() -> Self {
        Self::with(Speaker::new())
    }

    /// For rides without a window, which wait for every line. On any other
    /// than the main thread there are no voices: nobody may serve its loop.
    pub fn offline() -> Self {
        Self::with(audio::apple::main_thread().then(Speaker::new).flatten())
    }

    fn with(speaker: Option<Speaker>) -> Self {
        if let Some(speaker) = &speaker {
            speaker.warm_up();
        }
        Self {
            speaker,
            ..Self::default()
        }
    }

    /// The voices of the system, in its order.
    pub fn voices(&self) -> Vec<Voice> {
        #[cfg(test)]
        if self.canned.is_some() {
            return ["ko-KR", "en-US"]
                .map(|lang| Voice {
                    id: lang.into(),
                    name: lang.into(),
                    lang: lang.into(),
                    ..Voice::default()
                })
                .into();
        }
        let voices = self.speaker.iter().flat_map(Speaker::voices);
        voices
            .map(|v| Voice {
                id: v.id.clone(),
                name: v.name.clone(),
                lang: v.language.clone(),
                local: true,
                default: false,
            })
            .collect()
    }

    /// Obey a speak or silence message. Returns the serial of the line which
    /// has to stop sounding.
    pub fn message(&mut self, m: &serde_json::Value) -> Option<u64> {
        let id = m["id"].as_u64()?;
        let text = |key: &str| m[key].as_str().unwrap_or_default().to_owned();
        let number = |key: &str| m[key].as_f64().unwrap_or(1.);
        match m["type"].as_str()? {
            "silence" => self.give_up(id),
            "speak" => self.speak(&Line {
                id,
                text: text("text"),
                voice: text("voice"),
                language: Language::Korean, // The voice decides.
                rate: number("rate"),
                volume: number("volume"),
            }),
            _ => None,
        }
    }

    /// The line to silence, if this one is in progress.
    pub fn give_up(&mut self, id: u64) -> Option<u64> {
        self.line.take_if(|line| line.id == id).map(|line| line.serial)
    }

    /// Begin a line. Returns the one it replaces.
    pub fn speak(&mut self, line: &Line) -> Option<u64> {
        static SERIAL: AtomicU64 = AtomicU64::new(1);
        let (id, serial) = (line.id, SERIAL.fetch_add(1, Ordering::Relaxed));
        let previous = self.line.take().map(|line| line.serial);
        let accepted = self.speaker.as_ref().is_some_and(|speaker| {
            speaker.render(serial, &line.text, &line.voice, line.rate, line.volume as f32)
        });
        #[cfg(test)]
        let accepted = accepted || self.canned.is_some_and(|s| speech::can(serial, s));
        if accepted {
            self.line = Some(Spoken {
                id,
                serial,
                stage: Stage::Rendering,
            });
        } else {
            self.failed.push(id);
        }
        previous
    }

    /// A line which nothing would play.
    pub fn refuse(&mut self, id: u64) {
        self.failed.push(id);
    }

    /// Wait for the current line.
    pub fn finish(&self) {
        let start = std::time::Instant::now();
        while let Some(Spoken {
            serial,
            stage: Stage::Rendering,
            ..
        }) = self.line
            && !speech::ready(serial)
            && start.elapsed().as_secs() < 20
        {
            if audio::apple::main_thread() {
                audio::apple::run_loop(0.02);
            } else {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
    }

    /// The current line once it is complete: serial, sample rate and samples.
    pub fn rendered(&mut self) -> Option<(u64, f64, Vec<f32>)> {
        let line = self.line.as_mut()?;
        if line.stage != Stage::Rendering {
            return None;
        }
        let (hz, samples) = speech::take(line.serial)?;
        if samples.is_empty() {
            self.failed.push(line.id);
            self.line = None;
            return None;
        }
        line.stage = Stage::Queued;
        Some((line.serial, hz, samples))
    }

    /// The mixer began or ended a line. The event for the PA with its number
    /// of the line, unless it has given up the line.
    pub fn progress(&mut self, serial: u64, began: bool) -> Option<(u64, Progress)> {
        let line = self.line.as_mut().filter(|line| line.serial == serial)?;
        let id = line.id;
        if began {
            line.stage = Stage::Playing;
            return Some((id, Progress::Start));
        }
        self.line = None;
        Some((id, Progress::End))
    }

    #[cfg(test)]
    pub fn canned(seconds: f64) -> Self {
        Self {
            canned: Some(seconds),
            ..Self::default()
        }
    }

    pub fn failures(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.failed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(code: &str, dir: i32) -> Route {
        Route::catalog()
            .into_iter()
            .find(|r| r.code == code && r.dir == dir)
            .unwrap()
    }

    #[test]
    fn every_served_stop_has_bilingual_text_and_a_vehicle() {
        let mut served = 0;
        for r in &Route::catalog() {
            assert!(train(r).0.starts_with(&r.code[..2]), "{}", r.code);
            for (i, s) in r.stops.iter().enumerate() {
                let text = lines(r, i);
                assert_eq!(text.is_some(), s.serve);
                if let Some(lines) = text {
                    served += 1;
                    assert!(lines.approach.iter().all(|part| !part.is_empty()));
                    assert!(!lines.close[0].is_empty());
                }
            }
        }
        assert_eq!(served, scripts().values().map(HashMap::len).sum::<usize>());
        assert_eq!(train(&find("K2S", 1)), ("K2", "2058"));
        assert_eq!(train(&find("K2D", 1)), ("K2", "2045"));
        assert_eq!(train(&find("K1", 1)).0, "K1");
    }

    // Cues only. No speaker or output queue is ever opened here.
    #[test]
    fn one_leg_gives_the_web_cues_in_order() {
        let r = &find("K9X", 1);
        let mut pa = Announcement::new();
        let mut d = Drive::new(&r.stops[0]);
        d.doors = true;
        assert!(pa.cues(&d, r).is_empty());
        d.doors = false;
        let close = pa.cues(&d, r);
        assert!(close.len() == 1 && close[0].closing && close[0].text[0].contains("닫"));
        d.buzzer = 0.;
        d.notch = 5;
        let depart = pa.cues(&d, r);
        assert!(depart.len() == 1 && !depart[0].replace);
        assert!(depart[0].text[0].contains("급행") && depart[0].text[1].contains("express"));
        let next = r.stops.iter().skip(1).find(|s| s.serve).unwrap();
        assert_eq!(next.name, "마곡나루");
        d.speed = 16.;
        let mut heard = Vec::new();
        while d.position + 10. < f64::from(next.d) {
            d.position += 10.;
            for cue in pa.cues(&d, r) {
                heard.push((f64::from(next.d) - d.position, cue));
            }
        }
        assert_eq!(heard.len(), 1);
        let (distance, approach) = &heard[0];
        // An interchange is announced 30 s ahead, with the Seoul tune.
        assert!((470. ..480.).contains(distance), "{distance}");
        assert_eq!(approach.music, Some(false));
        assert!(approach.text[0].contains("마곡나루") && approach.text[1].contains("Magongnaru"));
        assert!(approach.replace);
        d.position = f64::from(next.d);
        d.speed = 0.;
        d.notch = 0;
        assert!(pa.cues(&d, r).is_empty());
        assert!(pa.trip.standing());
    }

    #[test]
    fn web_speech_messages_fail_without_a_speaker() {
        let mut speech = Speech::default();
        let speak = serde_json::json!({"type":"speak","id":4,"text":"옥수","voice":"x","rate":1,"volume":1});
        assert_eq!(speech.message(&speak), None);
        assert_eq!(speech.failures(), [4]);
        speech.refuse(4);
        assert_eq!(speech.failures(), [4]);
        for kind in ["silence", "music-stop"] {
            assert_eq!(
                speech.message(&serde_json::json!({"type":kind,"id":4})),
                None
            );
        }
        assert!(speech.failures().is_empty() && speech.voices().is_empty());
        assert!(speech.rendered().is_none() && speech.progress(4, true).is_none());
    }
}
