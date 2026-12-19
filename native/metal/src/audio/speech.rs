//! The voice of the on-board PA: one line at a time, rendered to memory for
//! the mixer. What is said and when comes from seoul_port's StationPa.
use super::apple;
use seoul_port::seoul::announcement::{Line, Progress, Voice};
use std::sync::atomic::{AtomicU64, Ordering};

mod synthesizer;
use synthesizer::Speaker;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Rendering,
    Queued,
    Playing,
}

#[derive(Default)]
pub struct Speech {
    speaker: Option<Speaker>,
    line: Option<Spoken>,
    failed: Vec<u64>,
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
    /// What the synthesizer and the mixer call it.
    serial: u64,
    stage: Stage,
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

    fn with(speaker: Option<Speaker>) -> Self {
        Self {
            speaker,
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
        let voices = speaker.voices(wait)?.iter();
        let voices = voices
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
        let accepted = accepted || self.canned.is_some_and(|s| synthesizer::can(serial, s));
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
            && !synthesizer::ready(serial)
            && start.elapsed().as_secs() < 20
        {
            if apple::main_thread() {
                apple::run_loop(0.02);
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
        let (hz, samples) = synthesizer::take(line.serial)?;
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
        assert!(speech.rendered().is_none() && speech.progress(4, true).is_none());
    }
}
