//! The voice of the on-board PA: one line at a time, rendered to memory for
//! the mixer. What is said and when comes from seoul_port's StationPa. A line
//! sounds as soon as its beginning is there, and the lines of the next stop
//! are made ahead.
use super::{
    RATE, apple,
    music::{Converter, Source, Stream, Tune},
};
use seoul_port::seoul::announcement::{Line, Progress, Voice};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};

mod synthesizer;
pub(super) use synthesizer::slow_down;
use synthesizer::{Aloud, Script, Speaker};

/// Seconds of sound to begin with. The synthesizer makes a second in much
/// less time.
const HEAD: f64 = 0.35;
/// Without any sound of a line for so many seconds, the system plays it.
const SLOW: f64 = 1.5;
/// After so many lines in a row, it does so at once.
const MISSES: u32 = 2;
/// No line is longer. Seconds.
const LONGEST: f64 = 90.;

#[derive(Default)]
pub struct Speech {
    speaker: Option<Speaker>,
    line: Option<Spoken>,
    failed: Vec<u64>,
    /// Lines are made ahead.
    ahead: bool,
    /// The system may play a line which cannot be made in memory, this loud.
    /// Not without a device: it would be heard.
    aloud: Option<f32>,
    /// How much longer than `SLOW` it waits before that.
    patience: f64,
    /// Lines in a row which could not be made in time.
    misses: u32,
    /// How the lines went which the system played.
    news: Vec<(u64, Progress)>,
    /// How the last line ended, and how many were asked for, reached their
    /// end and failed. For the information on the screen.
    last: &'static str,
    count: [u32; 3],
    /// Tests run off the main thread: a tone of so many seconds per line.
    #[cfg(test)]
    canned: Option<f64>,
    /// The system has not listed its voices yet.
    #[cfg(test)]
    pub late: bool,
}

struct Spoken {
    /// What the PA calls it. Every ride begins to count anew.
    id: u64,
    /// What the mixer calls it.
    serial: u64,
    /// What the synthesizer calls it.
    job: u64,
    script: Script,
    since: Instant,
    /// The system plays it: its number and whether it has begun.
    aloud: Option<(u64, bool)>,
    volume: f64,
    /// Samples read from the synthesizer.
    read: usize,
    /// Once the mixer has it.
    out: Option<(Arc<Stream>, Converter)>,
    /// All its samples are in the mixer.
    whole: bool,
}

impl Speech {
    /// The synthesizer needs the run loop of the main thread. Any thread may
    /// own the service.
    pub fn new() -> Self {
        Self::with(Speaker::new())
    }

    /// For rides without a window, which wait for every line. On any other
    /// than the main thread there are no voices: nobody may serve its loop.
    pub fn offline() -> Self {
        Self::with(apple::main_thread().then(Speaker::new).flatten())
    }

    /// Let the system play what cannot be made in memory. For `hushed` runs
    /// without a volume.
    pub fn allow_aloud(&mut self) {
        self.aloud = Some(if super::hushed() { 0. } else { 1. });
        // To try it where nothing fails.
        let test = std::env::var("SEOUL_SPEECH").unwrap_or_default();
        if test == "direct" {
            self.misses = MISSES;
        } else if let Some(seconds) = test.strip_prefix("late:").and_then(|s| s.parse().ok()) {
            slow_down(std::time::Duration::from_secs(seconds));
        }
    }

    /// Wait so many seconds more for a line made in memory.
    pub fn wait_longer(&mut self, seconds: f64) {
        self.patience = seconds;
    }

    fn with(speaker: Option<Speaker>) -> Self {
        Self {
            speaker,
            last: "없음",
            ..Self::default()
        }
    }

    /// The voices of the system, in its order. None as long as it has not
    /// listed them, unless one can `wait`.
    pub fn voices(&self, wait: bool) -> Option<Vec<Voice>> {
        #[cfg(test)]
        if self.late {
            return None;
        }
        #[cfg(test)]
        if self.canned.is_some() {
            let voices = ["ko-KR", "en-US"]
                .map(|lang| Voice {
                    id: lang.into(),
                    name: lang.into(),
                    lang: lang.into(),
                    ..Voice::default()
                });
            return Some(voices.into());
        }
        let Some(speaker) = &self.speaker else {
            return Some(Vec::new());
        };
        let voices = speaker.voices(wait)?;
        let voices = voices
            .iter()
            .map(|v| Voice {
                id: v.id.clone(),
                name: v.name.clone(),
                lang: v.language.clone(),
                local: true,
                default: false,
            })
            .collect();
        Some(voices)
    }

    /// Changes when `voices` has more to tell.
    pub fn lists(&self) -> u32 {
        #[cfg(test)]
        if self.canned.is_some() {
            return u32::from(!self.late);
        }
        self.speaker.as_ref().map_or(1, Speaker::lists)
    }

    fn end(&mut self, how: &'static str) -> Option<Spoken> {
        let line = self.line.take()?;
        if let Some((serial, _)) = line.aloud {
            synthesizer::hush(serial);
        }
        if let Some(speaker) = &self.speaker {
            speaker.done(line.job, self.ahead);
        }
        self.last = how;
        Some(line)
    }

    /// The line to silence, if this one is in progress.
    pub fn give_up(&mut self, id: u64) -> Option<u64> {
        let line = self.line.as_ref().filter(|line| line.id == id)?;
        let how = if line.out.is_some() { "도중에 멈춤" } else { "제때 못 만듦" };
        self.end(how).map(|line| line.serial)
    }

    /// Begin a line. Returns the one it replaces.
    pub fn speak(&mut self, line: &Line) -> Option<u64> {
        static SERIAL: AtomicU64 = AtomicU64::new(1);
        let previous = self.end("다음 줄에 밀림").map(|line| line.serial);
        self.count[0] += 1;
        let script = Script { text: line.text.clone(), voice: line.voice.clone(), speed: line.rate };
        let job = self.speaker.as_ref().and_then(|speaker| speaker.render(&script));
        #[cfg(test)]
        let job = job.or_else(|| self.canned.map(|s| synthesizer::can(&script, s)));
        match job {
            Some(job) => {
                self.line = Some(Spoken {
                    id: line.id,
                    serial: SERIAL.fetch_add(1, Ordering::Relaxed),
                    job,
                    script,
                    since: Instant::now(),
                    aloud: None,
                    volume: line.volume,
                    read: 0,
                    out: None,
                    whole: false,
                });
                if self.misses >= MISSES {
                    self.play_aloud();
                }
            }
            None => self.refuse(line.id),
        }
        previous
    }

    /// Make these soon, see `StationPa::upcoming`.
    pub fn ahead(&mut self, lines: Vec<(String, String, f64)>) {
        if let Some(speaker) = &self.speaker {
            self.ahead = true;
            speaker.ahead(lines.into_iter().map(|(text, voice, speed)| Script { text, voice, speed }).collect());
        }
    }

    /// The app leaves the screen.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn rest(&self) {
        if let Some(speaker) = &self.speaker {
            if let Some((serial, _)) = self.line.as_ref().and_then(|line| line.aloud) {
                synthesizer::hush(serial);
            }
            speaker.rest();
        }
    }

    /// Leave the line to the system, if it may.
    fn play_aloud(&mut self) -> bool {
        let (Some(volume), Some(line)) = (self.aloud, &mut self.line) else { return false };
        line.aloud = Some((synthesizer::aloud(&line.script, line.volume as f32 * volume), false));
        true
    }

    /// Nothing was made of the line.
    fn miss(&mut self, how: &'static str) {
        self.misses += 1;
        if !self.play_aloud() {
            self.fail(how);
        }
    }

    /// Nothing was made of the last line in memory.
    pub fn missed(&self) -> bool {
        self.misses > 0
    }

    /// A line which nothing would play.
    pub fn refuse(&mut self, id: u64) {
        self.last = "장치나 음성 없음";
        self.count[2] += 1;
        self.failed.push(id);
    }

    /// Wait for the current line.
    pub fn finish(&self) {
        let start = std::time::Instant::now();
        while let Some(Spoken { job, whole: false, .. }) = self.line
            && synthesizer::read(job, usize::MAX).is_some_and(|part| !part.complete)
            && start.elapsed().as_secs() < 20
        {
            synthesizer::tend();
            if apple::main_thread() {
                apple::run_loop(0.02);
            } else {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
    }

    /// Pass on what the synthesizer has made. Once per frame. The line for
    /// the mixer when its beginning is there, when all of it if `whole`.
    pub fn rendered(&mut self, whole: bool) -> Option<Tune> {
        synthesizer::tend();
        let line = self.line.as_mut().filter(|line| !line.whole)?;
        if let Some((serial, begun)) = &mut line.aloud {
            match synthesizer::how(*serial) {
                Aloud::Speaking if !*begun => {
                    *begun = true;
                    self.last = "직접 나오는 중";
                    self.news.push((line.id, Progress::Start));
                }
                Aloud::Over => {
                    self.news.push((line.id, Progress::End));
                    self.end("직접 끝까지 나옴");
                    self.count[1] += 1;
                }
                Aloud::Failed => self.fail("직접 재생도 안 됨"),
                _ => {}
            }
            return None;
        }
        let Some(part) = synthesizer::read(line.job, line.read) else {
            // Its samples are lost, e.g. while the app was away.
            line.whole = true;
            match &line.out {
                Some((stream, _)) => stream.close(),
                None => self.miss("합성이 끊김"),
            }
            return None;
        };
        if let Some((stream, converter)) = &mut line.out {
            // Not everything at once: this thread also draws.
            let most = part.hz as usize / 2;
            let end = part.complete && part.samples.len() <= most;
            let samples = &part.samples[..part.samples.len().min(most)];
            line.read += samples.len();
            stream.add(&converter.convert(samples, end));
            if end {
                stream.close();
                line.whole = true;
            }
            return None;
        }
        let voiced = part.samples.iter().position(|x| x.abs() >= 1e-4);
        let head = voiced.map_or(0., |at| (part.samples.len() - at) as f64 / part.hz);
        if !part.complete && (whole || head < HEAD) {
            if voiced.is_none() && self.aloud.is_some() && line.since.elapsed().as_secs_f64() > SLOW + self.patience {
                self.miss("합성이 늦음");
            }
            return None;
        }
        if voiced.is_none() {
            self.miss("소리 없는 합성");
            return None;
        }
        self.misses = 0;
        // All that is there. Later parts are small.
        let mut converter = Converter::new(part.hz);
        let samples = converter.convert(&part.samples, part.complete);
        let room = if part.complete { samples.len() } else { (LONGEST * f64::from(RATE)) as usize };
        let stream = Arc::new(Stream::new(room));
        stream.add(&samples);
        if part.complete {
            stream.close();
        }
        (line.read, line.whole) = (part.samples.len(), part.complete);
        line.out = Some((stream.clone(), converter));
        Some(Tune {
            id: line.serial,
            volume: line.volume as f32,
            hz: RATE,
            source: Source::Voice(stream),
        })
    }

    fn fail(&mut self, how: &'static str) {
        if let Some(line) = self.end(how) {
            self.failed.push(line.id);
            self.count[2] += 1;
        }
    }

    /// The line that is being made but cannot be heard yet.
    pub fn working(&self) -> Option<u64> {
        let silent = |line: &&Spoken| line.out.is_none() && line.aloud.is_none_or(|a| !a.1);
        self.line.as_ref().filter(silent).map(|line| line.id)
    }

    /// The mixer began or ended a line. The event for the PA with its number
    /// of the line, unless it has given up the line.
    pub fn progress(&mut self, serial: u64, began: bool) -> Option<(u64, Progress)> {
        let id = self.line.as_ref().filter(|line| line.serial == serial)?.id;
        if began {
            self.last = "나오는 중";
            return Some((id, Progress::Start));
        }
        self.end("끝까지 나옴");
        self.count[1] += 1;
        Some((id, Progress::End))
    }

    /// For the information on the screen: the voices, the lines made ahead
    /// and how the last one went.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn describe(&self) -> String {
        let voices = self.speaker.as_ref().and_then(|s| s.voices(false));
        let voices = voices.map_or_else(
            || "목록 없음".into(),
            |v| format!("{}(한국어 {})", v.len(), v.iter().filter(|v| v.language.starts_with("ko")).count()),
        );
        let (ready, making) = synthesizer::stock();
        let [asked, over, failed] = self.count;
        format!("음성 {voices} · 준비 {ready}+{making} · 방송 {asked}줄 끝 {over} 실패 {failed} · {}", self.last)
    }

    /// How many lines were asked for, reached their end and failed, and how
    /// the last one went.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn tally(&self) -> String {
        let [asked, over, failed] = self.count;
        format!("{asked}줄 끝 {over} 실패 {failed} · {}", self.last)
    }

    /// A voice which never makes anything in memory. The system may play its
    /// lines, without a sound.
    #[cfg(test)]
    pub fn stuck() -> Self {
        Self { canned: Some(-1.), aloud: Some(0.), ..Self::default() }
    }

    /// The system begins the line which it plays, or has come to its end.
    /// Whether there was one.
    #[cfg(test)]
    pub fn system(&self, over: bool) -> Option<bool> {
        let (serial, _) = self.line.as_ref()?.aloud?;
        Some(synthesizer::act(serial, if over { Aloud::Over } else { Aloud::Speaking }))
    }

    #[cfg(test)]
    pub fn canned(seconds: f64) -> Self {
        Self {
            canned: Some(seconds),
            ..Self::default()
        }
    }

    /// The lines which the system played instead of the mixer.
    pub fn heard(&mut self) -> Vec<(u64, Progress)> {
        std::mem::take(&mut self.news)
    }

    pub fn failures(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.failed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use seoul_port::seoul::announcement::Language;

    #[test]
    fn lines_fail_without_a_speaker() {
        let mut speech = Speech::default();
        let line = Line {
            id: 4,
            text: "옥수".into(),
            voice: "x".into(),
            language: Language::Korean,
            rate: 1.,
            volume: 1.,
        };
        assert_eq!(speech.speak(&line), None);
        assert_eq!(speech.failures(), [4]);
        speech.refuse(4);
        assert_eq!(speech.failures(), [4]);
        assert_eq!(speech.give_up(4), None);
        assert!(speech.failures().is_empty() && speech.voices(false).unwrap().is_empty());
        assert!(speech.rendered(false).is_none() && speech.progress(4, true).is_none());
    }

    fn line(id: u64, text: &str) -> Line {
        Line {
            id,
            text: text.into(),
            voice: "x".into(),
            language: Language::Korean,
            rate: 1.,
            volume: 0.5,
        }
    }

    /// The mixer gets the beginning of a line while the rest is being made.
    #[test]
    fn a_line_begins_before_it_is_complete() {
        let mut speech = Speech::canned(0.);
        speech.speak(&line(1, "앞부분부터"));
        let job = speech.line.as_ref().unwrap().job;
        let tone: Vec<f32> = (0..22050).map(|i| (i as f32 * 0.1).sin() * 0.5).collect();
        synthesizer::feed(job, &[0.; 4410], false);
        assert!(speech.rendered(false).is_none() && speech.working() == Some(1));
        synthesizer::feed(job, &tone, false);
        // Rides without a window take it in one piece.
        assert!(speech.rendered(true).is_none());
        let tune = speech.rendered(false).unwrap();
        let Source::Voice(stream) = &tune.source else { panic!() };
        assert!(stream.len() > 57_000 && tune.volume == 0.5 && speech.working().is_none());
        for _ in 0..3 {
            synthesizer::feed(job, &tone, false);
            assert!(speech.rendered(false).is_none());
        }
        synthesizer::feed(job, &[], true);
        while !speech.line.as_ref().unwrap().whole {
            assert!(speech.rendered(false).is_none());
        }
        // Nothing is missing at the seams.
        let all: Vec<f32> = [vec![0.; 4410], tone.repeat(4)].concat();
        let all = Converter::new(22050.).convert(&all, true);
        assert_eq!(stream.len(), all.len());
        assert!((0..all.len()).all(|i| stream.get(i) == all[i]));
        assert_eq!(speech.progress(tune.id, false), Some((1, Progress::End)));
    }

    /// Without permission a slow line is waited for: it would be heard in
    /// runs which must be silent.
    #[test]
    fn nothing_is_played_past_the_mixer_without_permission() {
        let mut speech = Speech::canned(0.);
        assert!(speech.aloud.is_none() && Speech::offline().aloud.is_none());
        speech.misses = MISSES;
        speech.speak(&line(3, "늦은 줄"));
        let serial = speech.line.as_ref().unwrap().job;
        synthesizer::feed(serial, &[], false);
        speech.line.as_mut().unwrap().since -= std::time::Duration::from_secs(4);
        assert!(speech.rendered(false).is_none() && speech.working() == Some(3));
        assert!(speech.line.as_ref().unwrap().aloud.is_none() && speech.heard().is_empty());
    }

    #[test]
    fn a_line_without_a_sound_fails() {
        let mut speech = Speech::canned(0.);
        speech.speak(&line(2, "소리 없음"));
        let job = speech.line.as_ref().unwrap().job;
        synthesizer::feed(job, &[0.; 22050], true);
        assert!(speech.rendered(false).is_none());
        assert_eq!(speech.failures(), [2]);
        assert!(speech.working().is_none());
    }
}
