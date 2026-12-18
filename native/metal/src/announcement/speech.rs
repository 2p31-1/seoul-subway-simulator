//! iOS on-board PA through AVSpeechSynthesizer. iOS forbids launching
//! processes, so the macOS `say` worker is replaced by the system
//! synthesizer, which keeps its own utterance queue off the main thread.

/// A voice listed by the system: name, BCP-47 language such as `ko-KR`,
/// and quality (1 default, 2 enhanced, 3 premium).
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub(super) struct Listed {
    pub name: String,
    pub language: String,
    pub quality: i64,
}

pub(super) const KOREAN: &[&str] = &["Yuna", "유나", "Sora", "소라", "Sunhi", "선히"];
pub(super) const ENGLISH: &[&str] = &[
    "Samantha", "Alex", "Ava", "Daniel", "Karen", "Moira", "Fiona", "Serena", "Allison",
];

/// The same preference as the macOS voices: a preferred name first, then
/// en-US among English voices, then the best quality. Never fall back to
/// a voice of another language.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub(super) fn pick(voices: &[Listed], language: &str, preferred: &[&str]) -> Option<usize> {
    voices
        .iter()
        .enumerate()
        .filter(|(_, v)| {
            v.language
                .split(['-', '_'])
                .next()
                .is_some_and(|l| l.eq_ignore_ascii_case(language))
        })
        .min_by_key(|(_, v)| {
            let rank = preferred.iter().position(|p| {
                v.name
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .eq_ignore_ascii_case(p)
            });
            (
                rank.unwrap_or(preferred.len()),
                v.language != "en-US",
                -v.quality,
            )
        })
        .map(|(i, _)| i)
}

#[cfg(target_os = "ios")]
pub(super) use ios::Speaker;

#[cfg(target_os = "ios")]
mod ios {
    use super::{ENGLISH, KOREAN, Listed, pick};
    use crate::audio::apple::{Id, NsString, class, msg, pool, string};

    // AVSpeechBoundaryImmediate
    const IMMEDIATE: isize = 0;

    /// Owns +1 references to the synthesizer and the chosen voices. Lives
    /// with Announcement on the app's main thread and is never sent.
    pub(in crate::announcement) struct Speaker {
        synth: Id,
        voices: [Id; 2],
        volume: std::cell::Cell<f32>,
    }

    impl Speaker {
        pub(in crate::announcement) fn new() -> Option<Self> {
            pool(|| {
                let synth_class = class("AVSpeechSynthesizer\0");
                if synth_class.is_null() {
                    return None;
                }
                // SAFETY: plain alloc/init and class-method calls on
                // AVFoundation classes; returned objects are retained here.
                unsafe {
                    let synth = msg!(msg!(synth_class, "alloc"; Id), "init"; Id);
                    if synth.is_null() {
                        return None;
                    }
                    Some(Self {
                        synth,
                        voices: choose(),
                        volume: std::cell::Cell::new(1.),
                    })
                }
            })
        }

        pub(in crate::announcement) fn stop(&self) {
            // SAFETY: synth is a live AVSpeechSynthesizer.
            pool(|| unsafe {
                msg!(self.synth, "stopSpeakingAtBoundary:", IMMEDIATE => isize; i8);
            });
        }

        /// Applies to utterances queued from now on.
        pub(in crate::announcement) fn set_volume(&self, volume: f32) {
            self.volume.set(volume);
        }

        /// Queue Korean then English after anything already speaking.
        pub(in crate::announcement) fn speak(&self, lines: [&str; 2]) {
            pool(|| {
                for (i, (voice, text)) in self.voices.iter().zip(lines).enumerate() {
                    if text.is_empty() || voice.is_null() {
                        continue;
                    }
                    let Some(text) = NsString::new(text) else {
                        continue;
                    };
                    // SAFETY: utterance is autoreleased into this pool; the
                    // synthesizer retains it for as long as it is queued.
                    unsafe {
                        let utterance = msg!(class("AVSpeechUtterance\0"),
                            "speechUtteranceWithString:", text.0 => Id; Id);
                        if utterance.is_null() {
                            continue;
                        }
                        msg!(utterance, "setVoice:", *voice => Id; ());
                        // Close to `say -r 185` / `-r 172` on macOS.
                        let rate = crate::audio::apple::default_speech_rate()
                            * if i == 0 { 1.06 } else { 1. };
                        msg!(utterance, "setRate:", rate => f32; ());
                        msg!(utterance, "setVolume:", self.volume.get() => f32; ());
                        msg!(self.synth, "speakUtterance:", utterance => Id; ());
                    }
                }
            });
        }
    }

    impl Drop for Speaker {
        fn drop(&mut self) {
            self.stop();
            // SAFETY: releases the +1 references taken in new/choose.
            unsafe {
                for v in self.voices {
                    if !v.is_null() {
                        msg!(v, "release"; ());
                    }
                }
                msg!(self.synth, "release"; ());
            }
        }
    }

    /// Retained Korean and English voices, or null when none is installed.
    unsafe fn choose() -> [Id; 2] {
        unsafe {
            let all = msg!(class("AVSpeechSynthesisVoice\0"), "speechVoices"; Id);
            let count = if all.is_null() {
                0
            } else {
                msg!(all, "count"; usize)
            };
            let objects: Vec<Id> = (0..count)
                .map(|i| msg!(all, "objectAtIndex:", i => usize; Id))
                .collect();
            let listed: Vec<Listed> = objects
                .iter()
                .map(|&v| Listed {
                    name: string(msg!(v, "name"; Id)),
                    language: string(msg!(v, "language"; Id)),
                    quality: msg!(v, "quality"; isize) as i64,
                })
                .collect();
            [("ko", KOREAN), ("en", ENGLISH)].map(|(language, preferred)| {
                pick(&listed, language, preferred)
                    .map_or(std::ptr::null_mut(), |i| msg!(objects[i], "retain"; Id))
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(name: &str, language: &str, quality: i64) -> Listed {
        Listed {
            name: name.into(),
            language: language.into(),
            quality,
        }
    }

    #[test]
    fn ios_voice_selection_matches_macos_preferences() {
        let voices = [
            voice("Daniel", "en-GB", 1),
            voice("Eddy", "ko-KR", 1),
            voice("Samantha", "en-US", 1),
            voice("Yuna", "ko-KR", 1),
            voice("Yuna", "ko-KR", 2),
            voice("Thomas", "fr-FR", 3),
        ];
        assert_eq!(pick(&voices, "ko", KOREAN), Some(4));
        assert_eq!(pick(&voices, "en", ENGLISH), Some(2));
        let no_english = [voice("Yuna", "ko-KR", 1), voice("Thomas", "fr-FR", 1)];
        assert_eq!(pick(&no_english, "en", ENGLISH), None);
        // Any Korean voice beats a non-Korean one, even unnamed.
        assert_eq!(pick(&[voice("Minsu", "ko-KR", 1)], "ko", KOREAN), Some(0));
    }
}
