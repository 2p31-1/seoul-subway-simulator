//! AVSpeechSynthesizer on macOS and iOS. It writes to memory and plays
//! nothing itself, except for `aloud`.
use crate::audio::apple::{
    Id, NsString, class, contain, default_speech_rate, msg, on_main, pool, string,
};
use seoul_port::seoul::announcement::Language;
use std::{
    cell::RefCell,
    ffi::{c_int, c_ulong, c_void},
    mem::ManuallyDrop,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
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
    /// Synthesizers writing to memory with the serial of their last job.
    /// Several lines at once in one synthesizer mix up their buffers: a
    /// line came out with the 0.4 s of the one queued before it. So a line
    /// takes the newest only if that has finished, otherwise another one.
    /// Only the main thread has any. Its run loop brings the samples.
    /// They are left alone when the process ends.
    static WRITERS: RefCell<ManuallyDrop<Vec<(Synth, u64)>>> =
        const { RefCell::new(ManuallyDrop::new(Vec::new())) };
}

/// The voices of the system. To list them takes a tenth of a second on a Mac.
/// The iOS Simulator took minutes to answer for the first time after it had
/// booted. So a thread begins with the first speaker, and nobody who draws
/// may wait for it. The list may also come empty or without Korean at first.
static VOICES: Mutex<Option<Arc<[Voice]>>> = Mutex::new(None);
/// How many lists there were.
static LISTS: AtomicU32 = AtomicU32::new(0);

fn known() -> Option<Arc<[Voice]>> {
    VOICES.lock().ok()?.clone()
}
/// To try what a system does which is slow to list its voices, or never does.
/// SEOUL_SPEECH=stuck stops the first question for good, stuck:all every one,
/// and listed:30 answers after 30 seconds.
fn trouble() {
    static ASKED: AtomicU32 = AtomicU32::new(0);
    let first = ASKED.fetch_add(1, Ordering::Relaxed) == 0;
    let test = std::env::var("SEOUL_SPEECH").unwrap_or_default();
    while test == "stuck:all" || test == "stuck" && first {
        std::thread::park();
    }
    if let Some(seconds) = test.strip_prefix("listed:").and_then(|s| s.parse().ok()) {
        std::thread::sleep(Duration::from_secs(seconds));
    }
}

/// Ask the system, however long it takes. On any thread.
fn list() -> Arc<[Voice]> {
    trouble();
    // SAFETY: class-method calls on AVFoundation classes, on any thread.
    let voices: Arc<[Voice]> = pool(|| unsafe { installed() }).into();
    if let Ok(mut known) = VOICES.lock()
        && known.as_ref().is_none_or(|k| k.len() != voices.len())
    {
        *known = Some(voices.clone());
        LISTS.fetch_add(1, Ordering::Release);
    }
    voices
}

/// What is said, by whom and how fast.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Script {
    pub text: String,
    /// `Voice::id`.
    pub voice: String,
    pub speed: f64,
}

pub(super) struct Speaker(());

impl Speaker {
    pub(super) fn new() -> Option<Self> {
        if class("AVSpeechSynthesizer\0").is_null() {
            return None;
        }
        // Without a thread there are captions instead of voices.
        let _ = std::thread::Builder::new().name("voices".into()).spawn(warm_up);
        Some(Self(()))
    }

    /// The voices, or none as long as the system has not listed them.
    /// With `wait` this takes as long as the system does.
    pub(super) fn voices(&self, wait: bool) -> Option<Arc<[Voice]>> {
        known().or_else(|| wait.then(list))
    }

    /// Changes with the list of `voices`.
    pub(super) fn lists(&self) -> u32 {
        LISTS.load(Ordering::Acquire)
    }

    /// The job which makes this line now. One made ahead is taken over,
    /// finished or not. None if the voice is not known.
    pub(super) fn render(&self, script: &Script) -> Option<u64> {
        let voices = known()?;
        if script.text.is_empty() || !voices.iter().any(|v| v.id == script.voice) {
            return None;
        }
        let mut jobs = JOBS.lock().ok()?;
        if let Some(job) = jobs.iter_mut().find(|j| j.script == *script && !j.hopeless()) {
            job.urgent = true;
            return Some(job.serial);
        }
        // Something made ahead would only take the time of this one.
        let late: Vec<_> = jobs.iter().filter(|j| !j.complete && !j.urgent).map(|j| j.serial).collect();
        jobs.retain(|j| j.complete || j.urgent);
        drop(jobs);
        late.into_iter().for_each(quit);
        Some(write(script, true))
    }

    /// Make these lines while nothing else is to be made, the first first,
    /// and forget others.
    pub(super) fn ahead(&self, scripts: Vec<Script>) {
        let Ok(mut jobs) = JOBS.lock() else { return };
        let wanted = |j: &Job| j.urgent || scripts.contains(&j.script);
        let late: Vec<_> = jobs.iter().filter(|j| !j.complete && !wanted(j)).map(|j| j.serial).collect();
        jobs.retain(wanted);
        if jobs.iter().any(|j| !j.complete) {
            drop(jobs);
            return late.into_iter().for_each(quit);
        }
        let next = scripts.into_iter().find(|s| !jobs.iter().any(|j| j.script == *s));
        drop(jobs);
        late.into_iter().for_each(quit);
        if let Some(script) = next {
            write(&script, false);
        }
    }

    /// The line of this job is over. To `keep` it, it must be `ahead` soon.
    pub(super) fn done(&self, serial: u64, keep: bool) {
        let Ok(mut jobs) = JOBS.lock() else { return };
        jobs.iter_mut().filter(|j| j.serial == serial).for_each(|j| j.urgent = false);
        if !keep {
            jobs.retain(|j| j.serial != serial);
            drop(jobs);
            quit(serial);
        }
    }

    /// The app leaves. What a synthesizer does in the meantime is uncertain,
    /// so it begins anew.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub(super) fn rest(&self) {
        let Ok(mut jobs) = JOBS.lock() else { return };
        jobs.retain(|j| j.complete);
        drop(jobs);
        on_main(|| WRITERS.with_borrow_mut(|writers| writers.clear()));
    }
}

/// Stop a synthesizer, if it still makes this job.
fn quit(serial: u64) {
    on_main(move || {
        WRITERS.with_borrow_mut(|writers| {
            // Not to be used again: it may still send samples of the old line.
            writers.retain(|(_, last)| *last != serial);
        });
    });
}

/// When to ask for the voices, in seconds after the time before.
const ASKS: [u64; 8] = [0, 2, 5, 10, 20, 40, 60, 120];
/// No more than so many questions wait for an answer.
const OPEN: u32 = 4;

/// Ask at these times until an answer will do. One may never come: once the
/// iOS Simulator had not listed its voices after ten minutes, while the next
/// app had them within seconds. So each question has a thread of its own.
/// `ask` is told how many there were before.
fn inquire(pauses: &[Duration], ask: impl Fn(u32) -> bool + Send + Sync + 'static) {
    let state = Arc::new((ask, AtomicU32::new(0), AtomicBool::new(false)));
    for (n, pause) in (0..).zip(pauses) {
        std::thread::sleep(*pause);
        if state.2.load(Ordering::Acquire) {
            return;
        }
        if state.1.load(Ordering::Acquire) >= OPEN {
            continue;
        }
        state.1.fetch_add(1, Ordering::AcqRel);
        let shared = state.clone();
        let asked = std::thread::Builder::new().name("voices".into()).spawn(move || {
            if shared.0(n) {
                shared.2.store(true, Ordering::Release);
            }
            shared.1.fetch_sub(1, Ordering::AcqRel);
        });
        if asked.is_err() {
            state.1.fetch_sub(1, Ordering::AcqRel);
        }
    }
}

/// The voice the system would take for each language.
fn usual() -> Vec<Voice> {
    // SAFETY: class-method calls on AVFoundation classes, on any thread.
    pool(|| {
        [Language::Korean, Language::English]
            .into_iter()
            .filter_map(|language| {
                let tag = NsString::new(language.tag())?;
                unsafe {
                    let voice = msg!(class("AVSpeechSynthesisVoice\0"), "voiceWithLanguage:", tag.0 => Id; Id);
                    (!voice.is_null()).then(|| describe(voice))
                }
            })
            .collect()
    })
}
/// Go by the usual voices as long as there is no list. A later list replaces
/// them.
fn suppose() {
    let voices = usual();
    if !voices.is_empty()
        && let Ok(mut known) = VOICES.lock()
        && known.is_none()
    {
        *known = Some(voices.into());
        LISTS.fetch_add(1, Ordering::Release);
    }
}

/// The first line of a process takes a second. Load both voices once, before
/// they are needed. Then look again for voices which were not listed yet.
fn warm_up() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let warm = Mutex::new([false; 2]);
        inquire(&ASKS.map(Duration::from_secs), move |n| {
            let load = |voices: &[Voice]| {
                let Ok(mut warm) = warm.lock() else { return true };
                for (language, warm) in [Language::Korean, Language::English].into_iter().zip(&mut *warm) {
                    if let Some(i) = pick(voices, language).filter(|_| !*warm) {
                        *warm = true;
                        let text = if language == Language::Korean { "역" } else { "stop" };
                        write(&Script { text: text.into(), voice: voices[i].id.clone(), speed: 1. }, false);
                    }
                }
                *warm == [true; 2]
            };
            // This could stop as well. The next question goes without it.
            if n % 2 == 1 && known().is_none() {
                suppose();
                if let Some(voices) = known() {
                    load(&voices);
                }
            }
            load(&list())
        });
    });
}

/// Let the main thread write a line. One which fails ends up empty.
fn write(script: &Script, urgent: bool) -> u64 {
    static SERIAL: AtomicU64 = AtomicU64::new(1);
    let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut jobs) = JOBS.lock() {
        jobs.push(Job::new(serial, script.clone(), urgent));
    }
    let script = script.clone();
    on_main(move || {
        // Given up while it waited.
        if !JOBS.lock().is_ok_and(|jobs| jobs.iter().any(|j| j.serial == serial)) {
            return;
        }
        let mut begun = false;
        utter(&script, |line| begun = begin(line, serial));
        if !begun {
            finish(serial);
        }
    });
    serial
}

/// Hand an utterance to a synthesizer which is free. On the main thread.
fn begin(utterance: Id, serial: u64) -> bool {
    WRITERS.with_borrow_mut(|writers| {
        if writers.last().is_none_or(|w| writing(w.1)) {
            let Some(synth) = Synth::new() else { return false };
            writers.push((synth, serial));
            if writers.len() > 4 {
                let (_, old) = writers.remove(0);
                finish(old);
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

fn utter(script: &Script, send: impl FnOnce(Id)) {
    pool(|| {
        let (Some(text), Some(id)) = (NsString::new(&script.text), NsString::new(&script.voice)) else {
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
            msg!(utterance, "setRate:", rate(script.speed) => f32; ());
            send(utterance);
        }
    });
}

/// How a line goes which the synthesizer plays itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Aloud {
    Waiting,
    Speaking,
    Over,
    Failed,
}
/// Such lines with the time of their last change: one of the PA, one of the
/// radio.
static ALOUD: Mutex<Vec<(u64, Aloud, Instant)>> = Mutex::new(Vec::new());

thread_local! {
    /// The synthesizers of these lines. Only on the main thread.
    static SPEAKERS: RefCell<ManuallyDrop<Vec<(u64, Synth)>>> =
        const { RefCell::new(ManuallyDrop::new(Vec::new())) };
}

/// Where nothing can be made in memory: past the mixer, out of the
/// loudspeaker. Until `hush`.
pub(super) fn aloud(script: &Script, volume: f32) -> u64 {
    static SERIAL: AtomicU64 = AtomicU64::new(1);
    let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut now) = ALOUD.lock() {
        now.push((serial, Aloud::Waiting, Instant::now()));
    }
    let script = script.clone();
    on_main(move || {
        // Hushed while it waited.
        if how(serial) != Aloud::Waiting {
            return;
        }
        SPEAKERS.with_borrow_mut(|speakers| {
            if let Some(synth) = Synth::new() {
                // SAFETY: a live synthesizer, which retains the utterance.
                utter(&script, |line| unsafe {
                    msg!(line, "setVolume:", volume => f32; ());
                    msg!(synth.0, "speakUtterance:", line => Id; ());
                });
                speakers.push((serial, synth));
            }
        });
    });
    serial
}

pub(super) fn how(serial: u64) -> Aloud {
    let now = ALOUD.lock().ok();
    now.and_then(|now| now.iter().find(|n| n.0 == serial).map(|n| n.1)).unwrap_or(Aloud::Failed)
}

/// As if the system did this with a line. For tests, where it is silent.
#[cfg(test)]
pub(super) fn act(serial: u64, how: Aloud) -> bool {
    let mut now = ALOUD.lock().unwrap();
    let line = now.iter_mut().find(|n| n.0 == serial);
    line.map(|line| line.1 = how).is_some()
}

/// Stop a line of `aloud`. Every one must end with this.
pub(super) fn hush(serial: u64) {
    if let Ok(mut now) = ALOUD.lock() {
        now.retain(|n| n.0 != serial);
    }
    on_main(move || SPEAKERS.with_borrow_mut(|speakers| speakers.retain(|s| s.0 != serial)));
}

/// Look after the lines of `aloud`.
fn listen() {
    if !ALOUD.lock().is_ok_and(|now| now.iter().any(|n| matches!(n.1, Aloud::Waiting | Aloud::Speaking))) {
        return;
    }
    on_main(|| {
        let speaking: Vec<u64> = SPEAKERS.with_borrow(|speakers| {
            // SAFETY: live synthesizers.
            speakers.iter().filter(|(_, synth)| unsafe { msg!(synth.0, "isSpeaking"; i8) != 0 }).map(|s| s.0).collect()
        });
        let Ok(mut now) = ALOUD.lock() else { return };
        for (serial, how, since) in now.iter_mut() {
            let next = heard(*how, speaking.contains(serial), since.elapsed());
            if next != *how {
                (*how, *since) = (next, Instant::now());
            }
        }
    });
}

fn heard(how: Aloud, speaking: bool, time: Duration) -> Aloud {
    match how {
        Aloud::Waiting if speaking => Aloud::Speaking,
        Aloud::Waiting if time > Duration::from_secs(3) => Aloud::Failed,
        // No line is that short: it was refused.
        Aloud::Speaking if !speaking && time < Duration::from_millis(200) => Aloud::Failed,
        Aloud::Speaking if !speaking => Aloud::Over,
        _ => how,
    }
}

/// A line being made, or ready.
struct Job {
    serial: u64,
    script: Script,
    hz: f64,
    samples: Vec<f32>,
    complete: bool,
    /// A line waits for it or plays it.
    urgent: bool,
    /// The last time something came of it.
    fresh: Instant,
    /// Samples may be used from this time on. Only later in tests.
    open: Instant,
}
static JOBS: Mutex<Vec<Job>> = Mutex::new(Vec::new());

/// Not every voice sends the empty buffer which ends a line. Buffers come
/// many times faster than they are played, so after a pause that is all.
const PAUSE: Duration = Duration::from_millis(2500);
/// A synthesizer which sends nothing at all.
const DEAD: Duration = Duration::from_secs(12);

impl Job {
    fn new(serial: u64, script: Script, urgent: bool) -> Self {
        let now = Instant::now();
        let open = now + delay();
        Self { serial, script, hz: 0., samples: Vec::new(), complete: false, urgent, fresh: now, open }
    }

    /// Complete, but nothing to hear.
    fn hopeless(&self) -> bool {
        self.complete && self.samples.iter().all(|x| x.abs() < 1e-4)
    }
}

/// Close what has stopped without an end. Once per frame.
pub(super) fn tend() {
    listen();
    let Ok(mut jobs) = JOBS.lock() else { return };
    let mut stopped = Vec::new();
    for job in jobs.iter_mut().filter(|j| !j.complete) {
        let quiet = job.fresh.elapsed();
        if quiet > DEAD || quiet > PAUSE && !job.samples.is_empty() {
            job.complete = true;
            stopped.push(job.serial);
        }
    }
    // Something that failed ahead of time may be tried again.
    jobs.retain(|j| j.urgent || j.fresh.elapsed() < 3 * DEAD || !j.hopeless());
    // To stop one can bring its last samples, which need the lock.
    drop(jobs);
    stopped.into_iter().for_each(quit);
}

/// Test aid of `--ride-sound`: as if every line took this long to make.
static DELAY_MS: AtomicU64 = AtomicU64::new(0);
pub(in crate::audio) fn slow_down(time: Duration) {
    DELAY_MS.store(time.as_millis() as u64, Ordering::Relaxed);
}
fn delay() -> Duration {
    Duration::from_millis(DELAY_MS.load(Ordering::Relaxed))
}

/// Nothing more comes of this line.
fn finish(serial: u64) {
    if let Ok(mut jobs) = JOBS.lock() {
        jobs.iter_mut().filter(|j| j.serial == serial).for_each(|j| j.complete = true);
    }
}

/// Whether the synthesizer still works on a line.
fn writing(serial: u64) -> bool {
    JOBS.lock().is_ok_and(|jobs| jobs.iter().any(|j| j.serial == serial && !j.complete))
}

/// What there is of a line.
pub(super) struct Part {
    pub hz: f64,
    /// From the asked position on.
    pub samples: Vec<f32>,
    pub complete: bool,
}

/// None if the job is gone.
pub(super) fn read(serial: u64, from: usize) -> Option<Part> {
    let jobs = JOBS.lock().ok()?;
    let job = jobs.iter().find(|j| j.serial == serial)?;
    if job.open > Instant::now() {
        return Some(Part { hz: 0., samples: Vec::new(), complete: false });
    }
    Some(Part {
        hz: job.hz,
        samples: job.samples.get(from..).unwrap_or_default().to_vec(),
        complete: job.complete,
    })
}

/// Lines ready and in the making, for the information on the screen.
pub(super) fn stock() -> (usize, usize) {
    JOBS.lock().map_or((0, 0), |jobs| {
        let ready = jobs.iter().filter(|j| j.complete).count();
        (ready, jobs.len() - ready)
    })
}

/// A line of the tests: a tone of this length, at once.
#[cfg(test)]
pub(super) fn can(script: &Script, seconds: f64) -> u64 {
    static SERIAL: AtomicU64 = AtomicU64::new(1 << 40);
    let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
    let mut job = Job::new(serial, script.clone(), true);
    let tone = |i| (i as f32 * 0.1).sin() * 0.5;
    job.samples = (0..(seconds * 22050.) as usize).map(tone).collect();
    (job.hz, job.complete) = (22050., true);
    JOBS.lock().unwrap().push(job);
    serial
}

/// A job of the tests which gets its samples from them.
#[cfg(test)]
pub(super) fn feed(serial: u64, samples: &[f32], complete: bool) {
    let mut jobs = JOBS.lock().unwrap();
    let job = jobs.iter_mut().find(|j| j.serial == serial).unwrap();
    job.samples.extend(samples);
    (job.hz, job.complete, job.fresh) = (22050., complete, Instant::now());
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
    // SAFETY: as in `take`.
    let serial = unsafe { (*block).serial };
    if !contain(|| unsafe { take(serial, buffer) }) {
        finish(serial);
    }
}

unsafe fn take(serial: u64, buffer: Id) {
    // SAFETY: called by the synthesizer with our copied block and a live
    // buffer. Channel 0 holds frameLength samples `stride` apart, in the one
    // of three formats whose pointer is not null.
    unsafe {
        let frames = if buffer.is_null() {
            0
        } else {
            msg!(buffer, "frameLength"; u32) as usize
        };
        if frames == 0 {
            return finish(serial);
        }
        let hz = msg!(msg!(buffer, "format"; Id), "sampleRate"; f64);
        let stride = msg!(buffer, "stride"; usize);
        let float = msg!(buffer, "floatChannelData"; *const *const f32);
        let int = msg!(buffer, "int16ChannelData"; *const *const i16);
        let long = msg!(buffer, "int32ChannelData"; *const *const i32);
        let Ok(mut jobs) = JOBS.lock() else { return };
        let Some(job) = jobs.iter_mut().find(|j| j.serial == serial && !j.complete) else {
            return;
        };
        (job.hz, job.fresh) = (hz, Instant::now());
        let at = |i: usize| {
            if !float.is_null() {
                *(*float).add(i * stride)
            } else if !int.is_null() {
                f32::from(*(*int).add(i * stride)) / 32768.
            } else if !long.is_null() {
                (f64::from(*(*long).add(i * stride)) / 2147483648.) as f32
            } else {
                0. // An unknown format: the line counts as failed.
            }
        };
        job.samples.extend((0..frames).map(at));
    }
}

/// A live AVSpeechSynthesisVoice.
unsafe fn describe(v: Id) -> Voice {
    unsafe {
        Voice {
            id: string(msg!(v, "identifier"; Id)),
            name: string(msg!(v, "name"; Id)),
            language: string(msg!(v, "language"; Id)),
            quality: msg!(v, "quality"; isize) as i64,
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
                describe(msg!(all, "objectAtIndex:", i => usize; Id))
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
    fn a_question_without_an_answer_is_asked_again() {
        let ms = Duration::from_millis;
        let (send, asked) = std::sync::mpsc::channel();
        // The first two never return and the third has no Korean voice yet.
        inquire(&[ms(0), ms(1), ms(1), ms(100), ms(1500), ms(1)], move |n| {
            send.send(n).unwrap();
            while n < 2 {
                std::thread::park();
            }
            n == 3
        });
        // Each reports from its own thread: a busy machine may swap two of them.
        let mut asked: Vec<_> = asked.try_iter().collect();
        asked.sort_unstable();
        assert_eq!(asked, [0, 1, 2, 3]);
    }

    #[test]
    fn few_questions_wait_at_once() {
        let (send, asked) = std::sync::mpsc::channel();
        inquire(&[Duration::from_millis(60); 9], move |n| {
            send.send(n).unwrap();
            loop {
                std::thread::park();
            }
        });
        assert_eq!(asked.try_iter().count(), OPEN as usize);
    }

    #[test]
    fn a_line_played_by_the_system_has_a_start_and_an_end() {
        let ms = Duration::from_millis;
        assert_eq!(heard(Aloud::Waiting, false, ms(900)), Aloud::Waiting);
        assert_eq!(heard(Aloud::Waiting, false, ms(3100)), Aloud::Failed);
        assert_eq!(heard(Aloud::Waiting, true, ms(900)), Aloud::Speaking);
        assert_eq!(heard(Aloud::Speaking, true, ms(60_000)), Aloud::Speaking);
        assert_eq!(heard(Aloud::Speaking, false, ms(50)), Aloud::Failed);
        assert_eq!(heard(Aloud::Speaking, false, ms(4000)), Aloud::Over);
    }

    #[test]
    fn speed_follows_the_measured_scale() {
        assert_eq!(rate(1.), 0.5);
        assert!((rate(1.23) - 0.54).abs() < 0.005 && (rate(1.59) - 0.61).abs() < 0.01);
        assert!(rate(4.) < 0.66);
    }

    // Reads the voice list only. Nothing is queued, so nothing is heard.
    #[cfg(target_os = "macos")]
    #[test]
    fn system_voices_are_listed_without_speaking() {
        let speaker = Speaker::new().unwrap();
        let voices = speaker.voices(true).unwrap();
        assert_eq!(speaker.voices(false).map(|v| v.len()), Some(voices.len()));
        for v in &*voices {
            assert!(!v.id.is_empty() && !v.name.is_empty() && v.language.len() >= 2);
        }
        for (language, tag) in [(Language::Korean, "ko"), (Language::English, "en")] {
            // What it takes without the list is a voice of the list.
            for v in usual().iter().filter(|v| v.language.starts_with(tag)) {
                assert!(voices.iter().any(|known| known.id == v.id));
            }
            assert!(pick(&voices, language).is_none_or(|i| voices[i].language.starts_with(tag)));
        }
    }
}
