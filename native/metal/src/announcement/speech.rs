//! AVSpeechSynthesizer on macOS and iOS. `speak` plays through the system's
//! own queue, `render` writes the samples to memory and plays nothing.
use crate::audio::apple::{
    Id, NsString, class, default_speech_rate, main_thread, msg, on_main, pool, string,
};
use seoul_port::seoul::announcement::Language;
use std::{
    cell::RefCell,
    ffi::{c_int, c_ulong, c_void},
    mem::ManuallyDrop,
    sync::Mutex,
};

fn narrators(language: Language) -> &'static [&'static str] {
    match language {
        Language::Korean => &["yuna", "유나", "sunhi", "선히", "heami"],
        Language::English => &[
            "samantha", "aria", "jenny", "daniel", "karen", "moira", "ava", "alex",
        ],
    }
}

pub(super) struct Voice {
    pub id: String,
    pub name: String,
    pub language: String,
    quality: i64,
}

/// The choice of localVoice in src/seoul/announcement.ts: a narrator before
/// the exact locale, then the better recording. macOS also lists novelty
/// voices as en-US. Never falls back to a voice of another language.
fn pick(voices: &[Voice], language: Language) -> Option<usize> {
    let tag = language.tag();
    let score = |v: &Voice| {
        let narrator = v
            .name
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| narrators(language).contains(&word));
        let exact = v.language.replace('_', "-").eq_ignore_ascii_case(tag);
        (4 * narrator as i64 + 2 * exact as i64, v.quality)
    };
    (0..voices.len())
        .rev() // max_by_key keeps the last of equals.
        .filter(|&i| {
            let code = voices[i].language.get(..2);
            code.is_some_and(|code| code.eq_ignore_ascii_case(&tag[..2]))
        })
        .max_by_key(|&i| score(&voices[i]))
}

/// StationPA raises speech a little above the train.
pub(super) fn level(volume: f32) -> f32 {
    (volume * 1.35).min(1.)
}

/// AVSpeechUtterance.rate for a speed factor, limited as in StationPA. The
/// scale is not proportional: offline renders of Yuna and Samantha at 0.5,
/// 0.505, 0.515, 0.54, 0.61 and 0.75 ran 1, 1.04, 1.08, 1.23, 1.59 and 2.49
/// times as fast.
fn rate(speed: f64) -> f32 {
    default_speech_rate() + (0.175 * (speed.clamp(0.95, 1.85) - 1.)) as f32
}

/// An owned AVSpeechSynthesizer.
struct Synth(Id);

impl Synth {
    fn new() -> Option<Self> {
        let class = class("AVSpeechSynthesizer\0");
        if class.is_null() {
            return None;
        }
        // SAFETY: plain alloc/init; the returned object is owned here.
        let synth = unsafe { msg!(msg!(class, "alloc"; Id), "init"; Id) };
        (!synth.is_null()).then_some(Self(synth))
    }

    fn stop(&self) {
        const IMMEDIATE: isize = 0; // AVSpeechBoundaryImmediate
        // SAFETY: a live AVSpeechSynthesizer.
        pool(|| unsafe {
            msg!(self.0, "stopSpeakingAtBoundary:", IMMEDIATE => isize; i8);
        });
    }
}

impl Drop for Synth {
    fn drop(&mut self) {
        self.stop();
        // SAFETY: releases the +1 reference taken in new.
        unsafe { msg!(self.0, "release"; ()) }
    }
}

thread_local! {
    /// Synthesizers writing to memory with the serial of their last line.
    /// Several lines at once in one synthesizer mix up their buffers: a
    /// line came out with the 0.4 s of the one queued before it. So a line
    /// takes the newest only if that has finished, otherwise another one.
    /// Only the main thread has any. Its run loop brings the samples.
    /// They are left alone when the process ends.
    static WRITERS: RefCell<ManuallyDrop<Vec<(Synth, u64)>>> =
        const { RefCell::new(ManuallyDrop::new(Vec::new())) };
}

pub(super) struct Speaker {
    /// Plays through the system's queue. Only on the main thread.
    synth: Option<Synth>,
    voices: Vec<Voice>,
    chosen: [Option<usize>; 2],
}

impl Speaker {
    pub(super) fn new() -> Option<Self> {
        pool(|| {
            let synth = if main_thread() { Some(Synth::new()?) } else { None };
            // SAFETY: class-method calls on AVFoundation classes.
            let voices = unsafe { installed() };
            Some(Self {
                synth,
                chosen: [Language::Korean, Language::English].map(|l| pick(&voices, l)),
                voices,
            })
        })
    }

    pub(super) fn voices(&self) -> &[Voice] {
        &self.voices
    }

    pub(super) fn has(&self, language: Language) -> bool {
        self.chosen[language as usize].is_some()
    }

    pub(super) fn stop(&self) {
        self.synth.iter().for_each(Synth::stop);
    }

    /// Queue a line after anything already speaking.
    pub(super) fn speak(
        &self,
        text: &str,
        language: Language,
        speed: f64,
        volume: f32,
        delay: f64,
    ) {
        if let (Some(i), Some(synth)) = (self.chosen[language as usize], &self.synth) {
            utter(text, &self.voices[i].id, speed, volume, |line| {
                // SAFETY: a live utterance which the synthesizer retains.
                unsafe {
                    msg!(line, "setPreUtteranceDelay:", delay => f64; ());
                    msg!(synth.0, "speakUtterance:", line => Id; ());
                }
            });
        }
    }

    /// Write a line for a voice listed by `voices` to memory, giving up the
    /// one before. False if it cannot. Samples arrive on the run loop of
    /// the main thread, see `take`. No two lines may share a serial.
    pub(super) fn render(
        &self,
        serial: u64,
        text: &str,
        voice: &str,
        speed: f64,
        volume: f32,
    ) -> bool {
        on_main(|| {
            WRITERS.with_borrow(|writers| {
                if let Some((writer, last)) = writers.last()
                    && writing(*last)
                {
                    writer.stop();
                }
            });
        });
        if let Ok(mut lines) = LINES.lock() {
            // What is left is not wanted any more.
            lines.retain(|l| !l.complete);
            lines.iter_mut().for_each(Line::abandon);
        }
        let known = self.voices.iter().any(|v| v.id == voice);
        if text.is_empty() || !known {
            return false;
        }
        write(text, voice, (speed, volume), serial, true);
        true
    }

    /// The first line of a process takes a second, as long as StationPA
    /// waits for a voice. Load both voices before they are needed.
    pub(super) fn warm_up(&self) {
        for i in self.chosen.into_iter().flatten() {
            let voice = &self.voices[i];
            let text = if voice.language.starts_with("ko") {
                "역"
            } else {
                "stop"
            };
            let serial = u64::MAX - i as u64;
            write(text, &voice.id, (1., 0.), serial, false);
        }
    }
}

/// Let the main thread write a line. One which fails ends up empty.
fn write(text: &str, voice: &str, (speed, volume): (f64, f32), serial: u64, wanted: bool) {
    if let Ok(mut lines) = LINES.lock() {
        lines.push(Line {
            serial,
            wanted,
            ..Line::default()
        });
    }
    let (text, voice) = (text.to_owned(), voice.to_owned());
    on_main(move || {
        // Given up while it waited.
        let waits = |l: &Line| l.serial == serial && l.wanted == wanted;
        if !LINES.lock().is_ok_and(|lines| lines.iter().any(waits)) {
            return finish(serial);
        }
        let mut begun = false;
        utter(&text, &voice, speed, volume, |line| begun = begin(line, serial));
        if !begun {
            finish(serial);
        }
    });
}

/// Hand an utterance to a synthesizer which is free. On the main thread.
fn begin(utterance: Id, serial: u64) -> bool {
    WRITERS.with_borrow_mut(|writers| {
        if writers.last().is_none_or(|w| writing(w.1)) {
            let Some(synth) = Synth::new() else { return false };
            writers.push((synth, serial));
            if writers.len() > 4 {
                let (_, old) = writers.remove(0);
                if let Ok(mut lines) = LINES.lock() {
                    lines.retain(|l| l.serial != old);
                }
            }
        }
        let Some((synth, last)) = writers.last_mut() else {
            return false;
        };
        *last = serial;
        let block = Block {
            // SAFETY: only the address of the runtime's class.
            isa: &raw const _NSConcreteStackBlock,
            flags: 0,
            reserved: 0,
            invoke: receive,
            layout: &LAYOUT,
            serial,
        };
        // SAFETY: a live utterance, and the synthesizer copies the block,
        // which captures a plain number and needs no helpers.
        unsafe {
            msg!(synth.0, "writeUtterance:toBufferCallback:",
                utterance => Id, &raw const block => *const Block; ());
        }
        true
    })
}

fn utter(text: &str, voice: &str, speed: f64, volume: f32, send: impl FnOnce(Id)) {
    pool(|| {
        let (Some(text), Some(id)) = (NsString::new(text), NsString::new(voice)) else {
            return;
        };
        // SAFETY: voice and utterance are autoreleased into this pool; the
        // synthesizer retains the utterance for as long as it is queued.
        unsafe {
            let voice = msg!(class("AVSpeechSynthesisVoice\0"),
                "voiceWithIdentifier:", id.0 => Id; Id);
            let utterance = msg!(class("AVSpeechUtterance\0"),
                "speechUtteranceWithString:", text.0 => Id; Id);
            if voice.is_null() || utterance.is_null() {
                return;
            }
            msg!(utterance, "setVoice:", voice => Id; ());
            msg!(utterance, "setRate:", rate(speed) => f32; ());
            msg!(utterance, "setVolume:", volume.clamp(0., 1.) => f32; ());
            send(utterance);
        }
    });
}

/// Samples of a line being written.
#[derive(Default)]
struct Line {
    serial: u64,
    hz: f64,
    samples: Vec<f32>,
    complete: bool,
    wanted: bool,
}

impl Line {
    fn abandon(&mut self) {
        self.wanted = false;
        self.samples = Vec::new();
    }
}
static LINES: Mutex<Vec<Line>> = Mutex::new(Vec::new());

/// Nothing more comes of this line.
fn finish(serial: u64) {
    if let Ok(mut lines) = LINES.lock() {
        lines.retain(|l| l.serial != serial || l.wanted);
        lines.iter_mut().filter(|l| l.serial == serial).for_each(|l| l.complete = true);
    }
}

/// Whether the synthesizer still works on a line.
fn writing(serial: u64) -> bool {
    LINES
        .lock()
        .is_ok_and(|lines| lines.iter().any(|l| l.serial == serial && !l.complete))
}

/// Whether `take` has an answer.
pub(super) fn ready(serial: u64) -> bool {
    LINES
        .lock()
        .is_ok_and(|lines| lines.iter().any(|l| l.serial == serial && l.complete))
}

/// Sample rate and samples of a line, once it is complete.
pub(super) fn take(serial: u64) -> Option<(f64, Vec<f32>)> {
    let mut lines = LINES.lock().ok()?;
    let i = lines
        .iter()
        .position(|l| l.serial == serial && l.complete)?;
    let line = lines.swap_remove(i);
    Some((line.hz, line.samples))
}

/// A tone of this length, as if it had been rendered.
#[cfg(test)]
pub(super) fn can(serial: u64, seconds: f64) -> bool {
    let tone = |i| (i as f32 * 0.1).sin() * 0.5;
    LINES.lock().unwrap().push(Line {
        serial,
        hz: 22050.,
        samples: (0..(seconds * 22050.) as usize).map(tone).collect(),
        complete: true,
        wanted: true,
    });
    true
}

// An Objective-C block with one captured number.
#[repr(C)]
struct Block {
    isa: *const c_void,
    flags: c_int,
    reserved: c_int,
    invoke: unsafe extern "C" fn(*const Block, Id),
    layout: &'static Layout,
    serial: u64,
}
#[repr(C)]
struct Layout {
    reserved: c_ulong,
    size: c_ulong,
}
static LAYOUT: Layout = Layout {
    reserved: 0,
    size: size_of::<Block>() as c_ulong,
};
unsafe extern "C" {
    static _NSConcreteStackBlock: c_void;
}

/// One AVAudioPCMBuffer of a line. An empty one ends it.
unsafe extern "C" fn receive(block: *const Block, buffer: Id) {
    // SAFETY: called by the synthesizer with our copied block and a live
    // buffer. Channel 0 holds frameLength samples `stride` apart.
    unsafe {
        let Ok(mut lines) = LINES.lock() else { return };
        let serial = (*block).serial;
        let Some(line) = lines.iter_mut().find(|l| l.serial == serial) else {
            return;
        };
        let frames = if buffer.is_null() {
            0
        } else {
            msg!(buffer, "frameLength"; u32) as usize
        };
        if frames == 0 {
            drop(lines);
            return finish(serial);
        }
        if !line.wanted {
            return;
        }
        line.hz = msg!(msg!(buffer, "format"; Id), "sampleRate"; f64);
        let stride = msg!(buffer, "stride"; usize);
        let float = msg!(buffer, "floatChannelData"; *const *const f32);
        let int = msg!(buffer, "int16ChannelData"; *const *const i16);
        for i in 0..frames {
            line.samples.push(if !float.is_null() {
                *(*float).add(i * stride)
            } else if !int.is_null() {
                f32::from(*(*int).add(i * stride)) / 32768.
            } else {
                0.
            });
        }
    }
}

unsafe fn installed() -> Vec<Voice> {
    unsafe {
        let all = msg!(class("AVSpeechSynthesisVoice\0"), "speechVoices"; Id);
        let count = if all.is_null() {
            0
        } else {
            msg!(all, "count"; usize)
        };
        (0..count)
            .map(|i| {
                let v = msg!(all, "objectAtIndex:", i => usize; Id);
                Voice {
                    id: string(msg!(v, "identifier"; Id)),
                    name: string(msg!(v, "name"; Id)),
                    language: string(msg!(v, "language"; Id)),
                    quality: msg!(v, "quality"; isize) as i64,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(name: &str, language: &str, quality: i64) -> Voice {
        Voice {
            id: String::new(),
            name: name.into(),
            language: language.into(),
            quality,
        }
    }

    #[test]
    fn voice_choice_stays_within_the_language() {
        let mut voices = vec![
            voice("Albert", "en-US", 1),
            voice("Daniel", "en-GB", 1),
            voice("Eddy (한국어(대한민국))", "ko-KR", 1),
            voice("Samantha", "en-US", 1),
            voice("Yuna", "ko-KR", 1),
            voice("Yuna", "ko-KR", 2),
            voice("Thomas", "fr-FR", 3),
        ];
        assert_eq!(pick(&voices, Language::Korean), Some(5));
        assert_eq!(pick(&voices, Language::English), Some(3));
        // A narrator from elsewhere before a novelty voice.
        voices.remove(3);
        assert_eq!(pick(&voices, Language::English), Some(1));
        assert_eq!(pick(&voices[5..], Language::English), None);
        assert_eq!(pick(&voices[2..3], Language::Korean), Some(0));
    }

    #[test]
    fn speed_follows_the_measured_scale() {
        assert_eq!(rate(1.), 0.5);
        assert!((rate(1.23) - 0.54).abs() < 0.005 && (rate(1.59) - 0.61).abs() < 0.01);
        assert!(rate(4.) < 0.66 && level(0.74) < 1. && level(1.) == 1.);
    }

    // Reads the voice list only. Nothing is queued, so nothing is heard.
    #[cfg(target_os = "macos")]
    #[test]
    fn system_voices_are_listed_without_speaking() {
        let speaker = Speaker::new().unwrap();
        for v in speaker.voices() {
            assert!(!v.id.is_empty() && !v.name.is_empty() && v.language.len() >= 2);
        }
        for (i, tag) in speaker.chosen.iter().zip(["ko", "en"]) {
            assert!(i.is_none_or(|i| speaker.voices[i].language.starts_with(tag)));
        }
    }
}
