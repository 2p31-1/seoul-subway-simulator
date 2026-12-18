//! AVSpeechSynthesizer on macOS and iOS. It keeps its own utterance queue and
//! plays off the app thread.
use crate::audio::apple::{Id, NsString, class, default_speech_rate, msg, pool, string};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Language {
    Korean,
    English,
}

impl Language {
    fn tag(self) -> &'static str {
        match self {
            Self::Korean => "ko-KR",
            Self::English => "en-US",
        }
    }
    fn narrators(self) -> &'static [&'static str] {
        match self {
            Self::Korean => &["yuna", "유나", "sunhi", "선히", "heami"],
            Self::English => &[
                "samantha", "aria", "jenny", "daniel", "karen", "moira", "ava", "alex",
            ],
        }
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
            .any(|word| language.narrators().contains(&word));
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

/// Owns +1 references to the synthesizer. Lives on the app thread and is
/// never sent.
pub(super) struct Speaker {
    synth: Id,
    voices: Vec<Voice>,
    chosen: [Option<usize>; 2],
}

impl Speaker {
    pub(super) fn new() -> Option<Self> {
        pool(|| {
            let synth_class = class("AVSpeechSynthesizer\0");
            if synth_class.is_null() {
                return None;
            }
            // SAFETY: plain alloc/init and class-method calls on
            // AVFoundation classes; the returned object is owned here.
            unsafe {
                let synth = msg!(msg!(synth_class, "alloc"; Id), "init"; Id);
                if synth.is_null() {
                    return None;
                }
                let voices = installed();
                Some(Self {
                    synth,
                    chosen: [Language::Korean, Language::English].map(|l| pick(&voices, l)),
                    voices,
                })
            }
        })
    }

    pub(super) fn voices(&self) -> &[Voice] {
        &self.voices
    }

    pub(super) fn has(&self, language: Language) -> bool {
        self.chosen[language as usize].is_some()
    }

    pub(super) fn speaking(&self) -> bool {
        // SAFETY: synth is a live AVSpeechSynthesizer.
        pool(|| unsafe { msg!(self.synth, "isSpeaking"; i8) != 0 })
    }

    pub(super) fn stop(&self) {
        const IMMEDIATE: isize = 0; // AVSpeechBoundaryImmediate
        // SAFETY: as above.
        pool(|| unsafe {
            msg!(self.synth, "stopSpeakingAtBoundary:", IMMEDIATE => isize; i8);
        });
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
        if let Some(i) = self.chosen[language as usize] {
            self.queue(text, &self.voices[i].id, speed, volume, delay);
        }
    }

    /// Queue a line for a voice listed by `voices`. False if it cannot.
    pub(super) fn speak_as(&self, text: &str, voice: &str, speed: f64, volume: f32) -> bool {
        !text.is_empty() && self.queue(text, voice, speed, volume, 0.)
    }

    fn queue(&self, text: &str, voice: &str, speed: f64, volume: f32, delay: f64) -> bool {
        pool(|| {
            let (Some(text), Some(id)) = (NsString::new(text), NsString::new(voice)) else {
                return false;
            };
            // SAFETY: voice and utterance are autoreleased into this pool; the
            // synthesizer retains the utterance for as long as it is queued.
            unsafe {
                let voice = msg!(class("AVSpeechSynthesisVoice\0"),
                    "voiceWithIdentifier:", id.0 => Id; Id);
                let utterance = msg!(class("AVSpeechUtterance\0"),
                    "speechUtteranceWithString:", text.0 => Id; Id);
                if voice.is_null() || utterance.is_null() {
                    return false;
                }
                msg!(utterance, "setVoice:", voice => Id; ());
                msg!(utterance, "setRate:", rate(speed) => f32; ());
                msg!(utterance, "setVolume:", volume.clamp(0., 1.) => f32; ());
                msg!(utterance, "setPreUtteranceDelay:", delay => f64; ());
                msg!(self.synth, "speakUtterance:", utterance => Id; ());
            }
            true
        })
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        self.stop();
        // SAFETY: releases the +1 reference taken in new.
        unsafe { msg!(self.synth, "release"; ()) }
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
        assert!(!speaker.speaking());
        for v in speaker.voices() {
            assert!(!v.id.is_empty() && !v.name.is_empty() && v.language.len() >= 2);
        }
        for (i, tag) in speaker.chosen.iter().zip(["ko", "en"]) {
            assert!(i.is_none_or(|i| speaker.voices[i].language.starts_with(tag)));
        }
    }
}
